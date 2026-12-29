//! Slash prompt library — built-in corporate prompts plus team-custom prompts
//! discovered from `.meow/prompts/*.md`.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`. Zero panic on malformed
//! prompt files; a missing prompts directory is a no-op.

use std::path::Path;

/// A named prompt template with a short description for the picker UI.
#[derive(Debug, Clone)]
pub struct Prompt {
    pub name: &'static str,  // e.g. "review"
    pub label: &'static str, // e.g. "/review"
    pub description: &'static str,
    /// Template rendered into the composer. `{args}` is replaced with the
    /// user's trailing arguments; `{file}` with the active file path when set.
    pub template: &'static str,
}

/// Built-in corporate slash prompts, available in both the AI dock composer
/// and the inline `Ctrl+K` edit bar.
pub const BUILTIN_PROMPTS: &[Prompt] = &[
    Prompt {
        name: "review",
        label: "/review",
        description: "Code review focusing on bugs, edge cases, and security",
        template: "Review the following code for bugs, edge cases, and security issues. Be concise and actionable.{args}",
    },
    Prompt {
        name: "security",
        label: "/security",
        description: "OWASP / memory / secret-handling audit",
        template: "Perform an OWASP, memory-safety, and secret-handling audit of the following code. Flag any credentials, secrets, or unsafe patterns.{args}",
    },
    Prompt {
        name: "refactor",
        label: "/refactor",
        description: "Clarity, modularity, and idiomatic cleanup",
        template: "Refactor the following code for clarity, modularity, and idiomatic style. Preserve behavior.{args}",
    },
    Prompt {
        name: "tests",
        label: "/tests",
        description: "Unit & edge-case test generation",
        template: "Generate unit and edge-case tests for the following code. Include invalid-input and failure-path cases.{args}",
    },
    Prompt {
        name: "docs",
        label: "/docs",
        description: "Concise docstrings / API comments",
        template: "Write concise docstrings and API comments for the following code.{args}",
    },
];

/// Return the built-in prompt list.
pub fn builtin_prompts() -> &'static [Prompt] {
    BUILTIN_PROMPTS
}

/// Render a prompt template, replacing `{args}` with the user's trailing
/// arguments and `{file}` with the active file path (when non-empty).
pub fn render_prompt(prompt: &Prompt, args: &str, active_file: Option<&str>) -> String {
    let mut out = prompt.template.to_string();
    if !args.is_empty() {
        out = out.replace("{args}", format!(" {args}").as_str());
    } else {
        out = out.replace("{args}", "");
    }
    if let Some(file) = active_file.filter(|f| !f.is_empty()) {
        out = out.replace("{file}", file);
    } else {
        out = out.replace("{file}", "");
    }
    out
}

/// A team-custom prompt discovered from `.meow/prompts/<name>.md`.
#[derive(Debug, Clone)]
pub struct CustomPrompt {
    pub name: String,
    pub label: String,
    pub body: String,
}

/// Discover team-custom prompts from `<root>/.meow/prompts/*.md`.
/// Missing directory or malformed files are a no-op (never panics).
pub fn discover_custom(root: &Path) -> Vec<CustomPrompt> {
    let dir = root.join(".meow/prompts");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if name.is_empty() {
            continue;
        }
        let Ok(body) = std::fs::read_to_string(&path) else {
            continue;
        };
        let label = format!("/{name}");
        out.push(CustomPrompt { name, label, body });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_five_builtins() {
        assert_eq!(builtin_prompts().len(), 5);
        let names: Vec<&str> = builtin_prompts().iter().map(|p| p.name).collect();
        assert!(names.contains(&"review"));
        assert!(names.contains(&"security"));
        assert!(names.contains(&"refactor"));
        assert!(names.contains(&"tests"));
        assert!(names.contains(&"docs"));
    }

    #[test]
    fn render_replaces_args_and_file() {
        let p = &BUILTIN_PROMPTS[0];
        let out = render_prompt(p, "the login handler", Some("src/auth.rs"));
        assert!(out.contains("the login handler"));
        assert!(!out.contains("{args}"));
        assert!(!out.contains("{file}"));
    }

    #[test]
    fn render_replaces_file_placeholder() {
        let p = &BUILTIN_PROMPTS[0];
        let out = render_prompt(p, "", Some("src/auth.rs"));
        assert!(!out.contains("{file}"));
        // review template has no {file} placeholder, so file is not inserted.
        assert!(!out.contains("src/auth.rs"));
    }

    #[test]
    fn render_no_args_no_file() {
        let p = &BUILTIN_PROMPTS[0];
        let out = render_prompt(p, "", None);
        assert!(!out.contains("{args}"));
        assert!(!out.contains("{file}"));
    }

    #[test]
    fn discover_custom_reads_md_files() {
        let dir = std::env::temp_dir().join(format!("meow-prompts-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".meow/prompts")).unwrap();
        std::fs::write(dir.join(".meow/prompts/onboard.md"), "Welcome to the team.").unwrap();
        std::fs::write(dir.join(".meow/prompts/notes.md"), "Meeting notes.").unwrap();
        // Non-md file ignored.
        std::fs::write(dir.join(".meow/prompts/ignore.txt"), "not a prompt").unwrap();
        let custom = discover_custom(&dir);
        let names: Vec<&str> = custom.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["notes", "onboard"]);
        assert_eq!(custom[0].label, "/notes");
        assert_eq!(custom[0].body, "Meeting notes.");
    }

    #[test]
    fn discover_custom_missing_dir_no_op() {
        let dir = std::env::temp_dir().join(format!("meow-prompts-missing-{}", std::process::id()));
        let custom = discover_custom(&dir);
        assert!(custom.is_empty());
    }
}
