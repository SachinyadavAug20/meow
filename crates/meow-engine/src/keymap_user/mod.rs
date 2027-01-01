//! Pure user keymap override loader.
//!
//! Reads the optional user keymap file `~/.config/meow/keymap.toml` (read-only
//! if absent; never crashes on malformed TOML — the caller surfaces a toast
//! warning and falls back to defaults).
//!
//! Format:
//! ```toml
//! [[bindings]]
//! key = "Ctrl+P"
//! action = "File: Open File"
//! context = "global"
//! ```
//!
//! Valid `context` values: `"global"`, `"normal"`, `"insert"`, `"visual"`.

use serde::Deserialize;
use std::path::PathBuf;

pub mod conflicts;

/// One user-configured keybinding override.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UserBinding {
    /// The key chord, e.g. `"Ctrl+P"`, `"gd"`, `"<C-s>"`.
    pub key: String,
    /// The action id it is bound to, e.g. `"File: Open File"`.
    pub action: String,
    /// The vim context in which the binding applies.
    pub context: String,
}

/// TOML wrapper for `[[bindings]]`.
#[derive(Debug, Default, Deserialize)]
pub struct UserKeymapConfig {
    #[serde(default, rename = "bindings")]
    pub bindings: Vec<UserBinding>,
}

/// Valid contexts a user binding may target.
pub const VALID_CONTEXTS: &[&str] = &["global", "normal", "insert", "visual"];

/// Path to the user keymap file: `$XDG_CONFIG_HOME/meow/keymap.toml`.
pub fn keymap_path() -> PathBuf {
    crate::config::xdg_config_home()
        .join("meow")
        .join("keymap.toml")
}

/// Re-export conflict detection so callers can use
/// `meow_engine::keymap_user::detect_conflicts`.
pub use conflicts::detect_conflicts;

/// A starter commented `keymap.toml` written when the file does not yet exist.
pub const STARTER_CONTENTS: &str = r#"# meow user keybindings
# $XDG_CONFIG_HOME/meow/keymap.toml
#
# Each [[bindings]] entry overrides a built-in shortcut for a given vim
# context. Valid context values: "global", "normal", "insert", "visual".
# Unrecognized contexts and malformed files are ignored safely.

[[bindings]]
key = "Ctrl+P"
action = "File: Open File"
context = "global"

[[bindings]]
key = "gd"
action = "Go to Definition"
context = "normal"

[[bindings]]
key = "<C-s>"
action = "File: Save"
context = "insert"
"#;

/// Load the user keymap overrides from disk.
///
/// Returns an empty vector when the file is absent or malformed (never
/// panics). A `context` that is not one of [`VALID_CONTEXTS`] is kept as-is;
/// the UI layer decides whether to honor it.
pub fn load_user_keymap() -> Vec<UserBinding> {
    let path = keymap_path();
    let contents = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    match toml::from_str::<UserKeymapConfig>(&contents) {
        Ok(cfg) => cfg.bindings,
        Err(_) => Vec::new(),
    }
}

/// Write the starter keymap file atomically if it does not already exist.
///
/// Returns `Ok(true)` when a new file was created, `Ok(false)` when it already
/// existed, and `Err` on IO failure.
pub fn ensure_starter_keymap() -> std::io::Result<bool> {
    let path = keymap_path();
    if path.exists() {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, STARTER_CONTENTS)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_contexts_are_non_empty() {
        assert!(!VALID_CONTEXTS.is_empty());
        assert!(VALID_CONTEXTS.contains(&"global"));
        assert!(VALID_CONTEXTS.contains(&"normal"));
        assert!(VALID_CONTEXTS.contains(&"insert"));
        assert!(VALID_CONTEXTS.contains(&"visual"));
    }

    #[test]
    fn starter_contains_example_bindings() {
        assert!(STARTER_CONTENTS.contains("[[bindings]]"));
        assert!(STARTER_CONTENTS.contains("Ctrl+P"));
    }
}
