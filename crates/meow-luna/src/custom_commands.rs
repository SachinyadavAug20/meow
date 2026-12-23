//! User-defined Luna slash commands from `.meow/commands/*.md`.
//!
//! Pure Rust: scans the workspace-local `.meow/commands/` directory for
//! Markdown prompt templates, derives command names from file stems, and
//! expands `{{args}}` / `{{file}}` placeholders at dispatch time.

use std::path::Path;

/// A discovered user-defined slash command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomSlashCommand {
    /// Command name (lowercase file stem, e.g. "deploy" from `deploy.md`).
    pub name: String,
    /// Template content with `{{args}}` and `{{file}}` placeholders.
    pub template: String,
}

/// Valid command-name characters: lowercase letters, digits, `_`, `-`.
fn is_valid_name_char(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-'
}

/// Max template size in bytes (8 KB).
const MAX_TEMPLATE_BYTES: usize = 8_000;

/// Scan `<root>/.meow/commands/*.md` and return all valid custom commands,
/// sorted by name. Returns an empty vector when the directory is missing.
pub fn load_custom_commands(root: &Path) -> Vec<CustomSlashCommand> {
    let commands_dir = root.join(".meow").join("commands");
    let Ok(entries) = std::fs::read_dir(&commands_dir) else {
        return Vec::new();
    };
    let mut commands: Vec<CustomSlashCommand> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        if ext != "md" {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if stem.is_empty() || !stem.chars().all(is_valid_name_char) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if text.len() > MAX_TEMPLATE_BYTES {
            continue;
        }
        commands.push(CustomSlashCommand {
            name: stem.to_string(),
            template: text,
        });
    }
    commands.sort_by(|a, b| a.name.cmp(&b.name));
    commands
}

/// Render a custom command template for dispatch.
///
/// Replaces `{{args}}` with `args.trim()` and `{{file}}` with
/// `active_file.unwrap_or("(no active file)")`. If `{{args}}` was not present
/// in the template and `args` is non-empty, appends `\n\n{args}` cleanly.
pub fn render_custom_command(
    cmd: &CustomSlashCommand,
    args: &str,
    active_file: Option<&str>,
) -> String {
    let args_trimmed = args.trim();
    let file_str = active_file.unwrap_or("(no active file)");
    let has_args_placeholder = cmd.template.contains("{{args}}");
    let has_file_placeholder = cmd.template.contains("{{file}}");

    let mut rendered = cmd.template.replace("{{args}}", args_trimmed);
    rendered = rendered.replace("{{file}}", file_str);

    // If {{args}} was not in the template and args are non-empty, append them.
    // If the template already ends with a newline, use a single \n separator;
    // otherwise use \n\n.
    if !has_args_placeholder && !args_trimmed.is_empty() {
        if rendered.ends_with('\n') {
            rendered.push('\n');
        } else {
            rendered.push_str("\n\n");
        }
        rendered.push_str(args_trimmed);
    }

    // If neither placeholder was used and no args, the template stands alone.
    if !has_args_placeholder && !has_file_placeholder && args_trimmed.is_empty() {
        return rendered;
    }

    rendered
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_workspace(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "meow-custom-commands-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn discovers_custom_commands_sorted() {
        let root = temp_workspace("discover");
        fs::create_dir_all(root.join(".meow").join("commands")).unwrap();
        fs::write(root.join(".meow/commands/zebra.md"), "# zebra\n").unwrap();
        fs::write(root.join(".meow/commands/alpha.md"), "# alpha\n").unwrap();
        fs::write(root.join(".meow/commands/mid.md"), "# mid\n").unwrap();
        // Non-.md file should be ignored.
        fs::write(root.join(".meow/commands/ignore.txt"), "not a command\n").unwrap();
        // Invalid name should be ignored.
        fs::write(root.join(".meow/commands/Bad Name.md"), "# bad\n").unwrap();

        let commands = load_custom_commands(&root);
        let names: Vec<&str> = commands.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["alpha", "mid", "zebra"]);
    }

    #[test]
    fn returns_empty_when_dir_missing() {
        let root = temp_workspace("missing");
        let commands = load_custom_commands(&root);
        assert!(commands.is_empty());
    }

    #[test]
    fn expands_args_and_file() {
        let cmd = CustomSlashCommand {
            name: "deploy".to_string(),
            template: "Deploy {{args}} to {{file}}\n".to_string(),
        };
        let rendered = render_custom_command(&cmd, "production", Some("src/main.rs"));
        assert_eq!(rendered, "Deploy production to src/main.rs\n");
    }

    #[test]
    fn appends_args_when_no_placeholder() {
        let cmd = CustomSlashCommand {
            name: "review".to_string(),
            template: "Review the code:\n".to_string(),
        };
        let rendered = render_custom_command(&cmd, "the login flow", None);
        assert_eq!(rendered, "Review the code:\n\nthe login flow");
    }

    #[test]
    fn no_args_no_append() {
        let cmd = CustomSlashCommand {
            name: "ping".to_string(),
            template: "Pong!\n".to_string(),
        };
        let rendered = render_custom_command(&cmd, "", None);
        assert_eq!(rendered, "Pong!\n");
    }

    #[test]
    fn file_placeholder_fallback() {
        let cmd = CustomSlashCommand {
            name: "open".to_string(),
            template: "Open {{file}}\n".to_string(),
        };
        let rendered = render_custom_command(&cmd, "arg", None);
        assert_eq!(rendered, "Open (no active file)\n\narg");
    }

    #[test]
    fn ignores_oversized_templates() {
        let root = temp_workspace("oversized");
        fs::create_dir_all(root.join(".meow").join("commands")).unwrap();
        let big = "x".repeat(10_000);
        fs::write(root.join(".meow/commands/big.md"), &big).unwrap();
        let commands = load_custom_commands(&root);
        assert!(commands.is_empty());
    }
}
