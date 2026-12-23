//! Auto-discovery of workspace project rules (`.meow/rules.md` / `AGENTS.md`).
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`. Reads the rules file from
//! disk and truncates safely so it can be injected into Luna's system prompt
//! without ballooning the context.

use std::path::Path;

/// Discovered project rules for a workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRules {
    /// Path relative to the workspace root, e.g. `.meow/rules.md` or `AGENTS.md`.
    pub source_rel: String,
    /// File content, UTF-8, truncated to at most 8_000 bytes.
    pub content: String,
}

const MAX_BYTES: usize = 8_000;

/// Load project rules for `workspace_root`.
///
/// Checks `<root>/.meow/rules.md` first; if absent or empty, falls back to
/// `<root>/AGENTS.md`. Returns `None` when neither file exists or both are
/// whitespace-only. Content is truncated on a char boundary to `<= 8_000`
/// bytes (appending `"\n... [truncated]"` when truncated).
pub fn load_project_rules(workspace_root: &Path) -> Option<ProjectRules> {
    let candidates = [
        (".meow/rules.md", ".meow/rules.md"),
        ("AGENTS.md", "AGENTS.md"),
    ];

    for (file_name, source_rel) in candidates {
        let path = workspace_root.join(file_name);
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if text.trim().is_empty() {
            continue;
        }
        let content = truncate_bytes(&text, MAX_BYTES);
        return Some(ProjectRules {
            source_rel: source_rel.to_string(),
            content,
        });
    }

    None
}

/// Truncate `text` to at most `max_bytes` UTF-8 bytes on a char boundary.
/// Appends `"\n... [truncated]"` when truncation occurs.
fn truncate_bytes(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_string();
    }
    // Reserve room for the truncation marker.
    let marker = "\n... [truncated]";
    let budget = max_bytes.saturating_sub(marker.len());
    if budget == 0 {
        return marker.to_string();
    }
    let end = text
        .char_indices()
        .find_map(|(i, _)| (i >= budget).then_some(i))
        .unwrap_or(text.len());
    format!("{}{}", &text[..end], marker)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "meow-project-rules-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn prefers_meow_rules_md_over_agents_md() {
        let dir = temp_dir("precedence");
        fs::create_dir_all(dir.join(".meow")).unwrap();
        fs::write(dir.join(".meow/rules.md"), "RULES content\n").unwrap();
        fs::write(dir.join("AGENTS.md"), "AGENTS content\n").unwrap();
        let rules = load_project_rules(&dir).expect("rules present");
        assert_eq!(rules.source_rel, ".meow/rules.md");
        assert!(rules.content.contains("RULES content"));
        assert!(!rules.content.contains("AGENTS content"));
    }

    #[test]
    fn falls_back_to_agents_md() {
        let dir = temp_dir("fallback");
        fs::write(dir.join("AGENTS.md"), "AGENTS content\n").unwrap();
        let rules = load_project_rules(&dir).expect("rules present");
        assert_eq!(rules.source_rel, "AGENTS.md");
        assert!(rules.content.contains("AGENTS content"));
    }

    #[test]
    fn returns_none_when_missing() {
        let dir = temp_dir("missing");
        assert!(load_project_rules(&dir).is_none());
    }

    #[test]
    fn returns_none_when_whitespace_only() {
        let dir = temp_dir("whitespace");
        fs::write(dir.join("AGENTS.md"), "   \n  \n").unwrap();
        assert!(load_project_rules(&dir).is_none());
    }

    #[test]
    fn truncates_at_8000_bytes() {
        let dir = temp_dir("truncate");
        let long = "x".repeat(10_000);
        fs::write(dir.join("AGENTS.md"), &long).unwrap();
        let rules = load_project_rules(&dir).expect("rules present");
        assert!(
            rules.content.len() <= 8_000,
            "content too long: {}",
            rules.content.len()
        );
        assert!(rules.content.ends_with("\n... [truncated]"));
    }

    #[test]
    fn truncation_is_utf8_safe() {
        let dir = temp_dir("utf8");
        let text = "héllo wörld\n".repeat(2000);
        fs::write(dir.join("AGENTS.md"), &text).unwrap();
        let rules = load_project_rules(&dir).expect("rules present");
        // Must be valid UTF-8 after truncation.
        let _ = rules.content.as_str();
        assert!(rules.content.len() <= 8_000);
    }
}
