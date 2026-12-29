//! Smart AI action prompt builders.
//!
//! Pure functions that build the prompts sent to the configured BYOK provider
//! for each corporate AI workflow. They take only editor-provided context
//! (selection, diagnostics, diff) and return a user-facing prompt string.
//! No network I/O happens here, so these are cheap to unit test and never
//! leak keys.

/// Maximum number of context characters sent to the provider for a single
/// action. Keeps prompts bounded and cost-predictable for corporate BYOK.
pub const CONTEXT_MAX_CHARS: usize = 6000;

/// Truncate `text` to at most `max_chars` characters without splitting a
/// UTF-8 code point, appending a notice when truncation occurred.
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

/// Mask an API key for UI display, never returning the full key.
/// - empty / short → `••••`
/// - otherwise → `sk-…1234` style (first 4, ellipsis, last 4).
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

/// Build the `AI: Explain Selection` prompt.
pub fn explain_prompt(code: &str, label: &str) -> String {
    let code = truncate_context(code, CONTEXT_MAX_CHARS);
    format!(
        "Explain the following {label} concisely. Focus on what it does, how it\n\
        works, and any notable risks or limitations. Do not include the code\n\
        back in your answer unless it clarifies a point.\n\n\
        ```\n{code}\n```",
    )
}

/// Build the `AI: Refactor Selection` prompt.
pub fn refactor_prompt(code: &str, label: &str) -> String {
    let code = truncate_context(code, CONTEXT_MAX_CHARS);
    format!(
        "Propose a clean, idiomatic refactor of the following {label}. Preserve\n\
        existing behavior. Return a unified diff (prefixed with ```diff) plus a\n\
        brief rationale. Prioritize readability and correctness.\n\n\
        ```\n{code}\n```",
    )
}

/// Build the `AI: Fix Diagnostics at Cursor` prompt.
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

/// Build the `AI: Generate Unit Tests` prompt.
pub fn generate_tests_prompt(code: &str, label: &str) -> String {
    let code = truncate_context(code, CONTEXT_MAX_CHARS);
    format!(
        "Generate idiomatic unit tests for the following {label}. Cover the happy\n\
        path, edge cases, and error handling. Prefer the project's testing\n\
        conventions and return runnable code fenced by language.\n\n\
        ```\n{code}\n```",
    )
}

/// Build the AI commit message prompt from a staged `git diff`.
///
/// Enforces conventional commits: `<type>: <subject>` with a `<= 72` char
/// subject line and an optional body. Returns the prompt only; the caller
/// feeds it to the provider and writes the result into the commit input.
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
}
