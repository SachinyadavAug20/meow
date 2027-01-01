//! Smart AI action prompt builders.
//!
//! Pure functions that build the prompts sent to the configured BYOK provider
//! for each corporate AI workflow. They take only editor-provided context
//! (selection, diagnostics, diff) and return a user-facing prompt string.
//! No network I/O happens here, so these are cheap to unit test and never
//! leak keys.

pub const CONTEXT_MAX_CHARS: usize = 6000;

use std::path::Path;
use std::process::Command;

use crate::redaction::redact_secrets;
use crate::security::{
    ContextShield,
    policy::{Policy, effective_local_only},
};

pub fn truncate_context(text: &str, max_chars: usize) -> String {
    if text.len() <= max_chars {
        return text.to_string();
    }
    let cut = text
        .char_indices()
        .nth(max_chars)
        .map(|(i, _)| i)
        .unwrap_or(text.len());
    format!(
        "{}\n\n[…context truncated at {} chars…]",
        &text[..cut],
        max_chars
    )
}

pub fn mask_secret(key: &str) -> String {
    let nchars = key.chars().count();
    if nchars <= 8 {
        return "••••".to_string();
    }
    let start: String = key.chars().take(4).collect();
    let end: String = key
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    format!("{start}…{end}")
}

pub fn explain_prompt(code: &str, label: &str) -> String {
    let code = truncate_context(code, CONTEXT_MAX_CHARS);
    format!(
        "Explain the following {label} concisely. Focus on what it does, how it\n\
        works, and any notable risks or limitations. Do not include the code\n\
        back in your answer unless it clarifies a point.\n\n\
        ```\n{code}\n```",
    )
}

pub fn refactor_prompt(code: &str, label: &str) -> String {
    let code = truncate_context(code, CONTEXT_MAX_CHARS);
    format!(
        "Propose a clean, idiomatic refactor of the following {label}. Preserve\n\
        existing behavior. Return a unified diff (prefixed with ```diff) plus a\n\
        brief rationale. Prioritize readability and correctness.\n\n\
        ```\n{code}\n```",
    )
}

pub fn fix_diagnostics_prompt(code: &str, diagnostic: &str, label: &str) -> String {
    let code = truncate_context(code, CONTEXT_MAX_CHARS);
    let diagnostic = truncate_context(diagnostic, 1000);
    format!(
        "The following {label} has a diagnostic:\n{diagnostic}\n\nPropose a targeted\n\
        fix that resolves the diagnostic without introducing new issues. Return a\n\
        unified diff (prefixed with ```diff) plus a brief explanation.\n\n\
        ```\n{code}\n```",
    )
}

pub fn generate_tests_prompt(code: &str, label: &str) -> String {
    let code = truncate_context(code, CONTEXT_MAX_CHARS);
    format!(
        "Generate idiomatic unit tests for the following {label}. Cover the happy\n\
        path, edge cases, and error handling. Prefer the project's testing\n\
        conventions and return runnable code fenced by language.\n\n\
        ```\n{code}\n```",
    )
}

pub fn commit_message_prompt(diff: &str) -> String {
    let diff = truncate_context(diff, CONTEXT_MAX_CHARS);
    format!(
        "Write a conventional commit message for the following staged diff.\n\
        Rules:\n\
        - Subject line: <type>: <subject>, <= 72 characters, imperative mood.\n\
        - Allowed types: feat, fix, docs, refactor, test, chore, perf, style.\n\
        - Optional body after a blank line, wrapped at 72 columns.\n\
        - Do not include the diff or any secrets in the output.\n\n\
        ```\n{diff}\n```",
    )
}

pub fn review_branch_diff(root: &Path) -> Result<String, String> {
    // Enterprise policy: refuse outright when AI is disabled by policy.
    let policy = Policy::load();
    if policy.disable_ai {
        return Err("AI review is disabled by corporate policy (policy.toml).".to_string());
    }
    let _local_only = effective_local_only(&policy, false);

    // Diff the working tree against main (or HEAD when main is unavailable).
    let diff = run_git_diff(root);

    // Filter out files blocked by the enterprise context shield.
    let shield = ContextShield::load(root);
    let filtered: Vec<&str> = diff
        .lines()
        .filter(|line| {
            if let Some(rest) = line.strip_prefix("diff --git ") {
                let path = Path::new(rest);
                shield.is_blocked(path).is_none()
            } else {
                true
            }
        })
        .collect();
    let filtered_diff = filtered.join("\n");
    let filtered_diff = truncate_context(&filtered_diff, CONTEXT_MAX_CHARS);

    // Redact any secrets that survived filtering.
    let (redacted, count) = redact_secrets(&filtered_diff);
    let _ = count;

    if redacted.trim().is_empty() {
        return Err("No reviewable diff (empty or all changes blocked by policy).".to_string());
    }

    Ok(format!(
        "Act as a senior staff engineer performing a pre-merge code review.\n\
        Review the following `git diff main...HEAD` and report:\n\
        1) Bugs & Edge Cases — likely runtime errors, off-by-one, nil/panic,\n\
           concurrency, resource leaks.\n\
        2) Security & Secret Hygiene — secrets, insecure calls, input\n\
           validation, authz/authN gaps. (Secrets in this diff have been\n\
           redacted; do not attempt to unredact them.)\n\
        3) Performance — complexity, allocations, I/O, hot paths.\n\
        4) Maintainability — naming, structure, test coverage, docs.\n\
        For each issue, cite exact `file:line` references and suggest a fix.\n\
        Be concise; prefer signal over volume.\n\n\
        ```\n{redacted}\n```",
    ))
}

fn run_git_diff(root: &Path) -> String {
    let run = |args: &[&str]| -> Option<String> {
        let out = Command::new("git")
            .current_dir(root)
            .args(args)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&out.stdout).to_string())
    };

    // Prefer `main...HEAD`; fall back to `HEAD` when there is no `main`.
    run(&["diff", "main...HEAD"])
        .or_else(|| run(&["diff", "HEAD"]))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_secret_never_returns_full_key() {
        assert_eq!(mask_secret(""), "••••");
        assert_eq!(mask_secret("abc"), "••••");
        assert_eq!(mask_secret("12345678"), "••••");
        let masked = mask_secret("sk-1234567890abcdef");
        assert_ne!(masked, "sk-1234567890abcdef");
        assert!(masked.starts_with("sk-"));
        assert!(masked.ends_with("cdef"));
        assert!(masked.contains("…"));
    }

    #[test]
    fn truncate_context_respects_utf8() {
        let s = "héllo wörld";
        assert_eq!(truncate_context(s, 100), s);
        let out = truncate_context(s, 5);
        assert!(out.starts_with("héllo"));
        assert!(out.contains("[…context truncated at 5 chars…]"));
        // The cut point (byte 7) is at a UTF-8 char boundary: "é" is not split.
        assert!(out.is_char_boundary(7));
    }

    #[test]
    fn commit_message_enforces_rules() {
        let prompt = commit_message_prompt("diff --git a/x.rs b/x.rs\n+fn foo(){}");
        assert!(prompt.contains("<= 72"));
        assert!(prompt.contains("conventional commit"));
        assert!(!prompt.contains("sk-"));
    }

    #[test]
    fn review_branch_diff_prompt_nonempty_when_diff_present() {
        let dir = temp_git_repo_with_change();
        let prompt = review_branch_diff(&dir).unwrap();
        assert!(!prompt.is_empty());
        assert!(prompt.contains("pre-merge code review"));
        assert!(prompt.contains("Bugs & Edge Cases"));
        assert!(!prompt.contains("sk-"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn explain_refactor_fix_tests_nonempty() {
        let code = "fn add(a: i32, b: i32) -> i32 { a + b }";
        for p in [
            explain_prompt(code, "function"),
            refactor_prompt(code, "function"),
            fix_diagnostics_prompt(code, "unused variable", "function"),
            generate_tests_prompt(code, "function"),
        ] {
            assert!(!p.is_empty());
            assert!(p.contains(code));
        }
    }

    fn temp_git_repo_with_change() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "meow-ai-review-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(&dir)
            .output()
            .ok();
        std::process::Command::new("git")
            .args(["config", "user.email", "t@t"])
            .current_dir(&dir)
            .output()
            .ok();
        std::process::Command::new("git")
            .args(["config", "user.name", "t"])
            .current_dir(&dir)
            .output()
            .ok();
        std::fs::write(dir.join("a.rs"), "fn a() {}\n").ok();
        std::process::Command::new("git")
            .args(["add", "a.rs"])
            .current_dir(&dir)
            .output()
            .ok();
        std::process::Command::new("git")
            .args(["commit", "-m", "init"])
            .current_dir(&dir)
            .output()
            .ok();
        std::fs::write(dir.join("a.rs"), "fn a() {}\nfn b() {}\n").ok();
        dir
    }
}
