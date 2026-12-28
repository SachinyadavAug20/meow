//! Configuration loading and layered resolution.
//!
//! Resolution order (highest priority wins):
//!   1. Runtime session changes (held by the UI layer).
//!   2. Workspace config: `<root>/.meow/config.toml`
//!   3. Global user config: `~/.config/meow/config.toml` (`$XDG_CONFIG_HOME`)
//!   4. Built-in opinionated defaults (`meow-core::config::AppConfig::defaults`)
//!
//! meow-engine stays pure (no gpui); file I/O and path resolution live here.
//! meow-ui applies the resolved config to the theme engine and editor.

use meow_core::config::{AppConfig, KeymapConfig, TaskConfig, merge};
use std::path::{Path, PathBuf};

/// Directory name for per-workspace configuration (like `.vscode/`).
pub const MEOW_DIR: &str = ".meow";
/// Config file name.
pub const CONFIG_FILE: &str = "config.toml";
/// Tasks file name.
pub const TASKS_FILE: &str = "tasks.toml";
/// Keymaps file name.
pub const KEYMAPS_FILE: &str = "keymaps.toml";
/// Ignore file name.
pub const IGNORE_FILE: &str = "ignore";

/// Resolve the XDG config home, falling back to `~/.config`.
pub fn xdg_config_home() -> PathBuf {
    std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs_home().join(".config"))
}

/// Global user config path: `$XDG_CONFIG_HOME/meow/config.toml`.
pub fn global_config_path() -> PathBuf {
    xdg_config_home().join("meow").join(CONFIG_FILE)
}

/// Workspace config path: `<root>/.meow/config.toml`.
pub fn workspace_config_path(root: &Path) -> PathBuf {
    root.join(MEOW_DIR).join(CONFIG_FILE)
}

/// Load the global user config, falling back to defaults if absent or malformed
/// (never panics).
pub fn load_global_config() -> AppConfig {
    let path = global_config_path();
    match std::fs::read_to_string(&path) {
        Ok(contents) => match toml::from_str::<AppConfig>(&contents) {
            Ok(cfg) => cfg,
            Err(_) => AppConfig::defaults(),
        },
        Err(_) => AppConfig::defaults(),
    }
}

/// Load the workspace config, falling back to defaults if absent or malformed
/// (never panics).
pub fn load_workspace_config(root: &Path) -> AppConfig {
    let path = workspace_config_path(root);
    match std::fs::read_to_string(&path) {
        Ok(contents) => match toml::from_str::<AppConfig>(&contents) {
            Ok(cfg) => cfg,
            Err(_) => AppConfig::defaults(),
        },
        Err(_) => AppConfig::defaults(),
    }
}

/// Resolve the full layered config for a workspace root: defaults < global <
/// workspace. Malformed TOML falls back to defaults at that layer (never
/// panics).
pub fn resolve_config(root: &Path) -> AppConfig {
    let defaults = AppConfig::defaults();
    let global = load_global_config();
    let merged = merge(&defaults, &global);
    let workspace = load_workspace_config(root);
    merge(&merged, &workspace)
}

/// Write a config TOML string to a path atomically, creating parent
/// directories as needed.
///
/// The contents are written to a temporary sibling file and then renamed over
/// the target, so a crash mid-write never leaves a partially-written config.
/// Returns an error if the write or rename fails.
pub fn write_config(path: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut tmp = path.with_extension("tmp.meow");
    tmp.set_file_name(format!(
        ".{}.{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("config"),
        std::process::id()
    ));
    std::fs::write(&tmp, contents)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Global tasks path: `$XDG_CONFIG_HOME/meow/tasks.toml`.
pub fn global_tasks_path() -> PathBuf {
    xdg_config_home().join("meow").join(TASKS_FILE)
}

/// Workspace tasks path: `<root>/.meow/tasks.toml`.
pub fn workspace_tasks_path(root: &Path) -> PathBuf {
    root.join(MEOW_DIR).join(TASKS_FILE)
}

/// Global keymaps path: `$XDG_CONFIG_HOME/meow/keymaps.toml`.
pub fn global_keymaps_path() -> PathBuf {
    xdg_config_home().join("meow").join(KEYMAPS_FILE)
}

/// Workspace keymaps path: `<root>/.meow/keymaps.toml`.
pub fn workspace_keymaps_path(root: &Path) -> PathBuf {
    root.join(MEOW_DIR).join(KEYMAPS_FILE)
}

/// Load tasks from a `tasks.toml` file, falling back to empty if absent or
/// malformed (never panics).
pub fn load_tasks(path: &Path) -> TaskConfig {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|contents| toml::from_str::<TaskConfig>(&contents).ok())
        .unwrap_or_default()
}

/// Load and merge tasks from global + workspace `tasks.toml` files.
pub fn resolve_tasks(root: &Path) -> TaskConfig {
    let global = load_tasks(&global_tasks_path());
    let workspace = load_tasks(&workspace_tasks_path(root));
    TaskConfig::merge(&global, &workspace)
}

/// Load keymaps from a `keymaps.toml` file, falling back to empty if absent or
/// malformed (never panics).
pub fn load_keymaps(path: &Path) -> KeymapConfig {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|contents| toml::from_str::<KeymapConfig>(&contents).ok())
        .unwrap_or_default()
}

/// Load and merge keymaps from global + workspace `keymaps.toml` files.
pub fn resolve_keymaps(root: &Path) -> KeymapConfig {
    let global = load_keymaps(&global_keymaps_path());
    let workspace = load_keymaps(&workspace_keymaps_path(root));
    KeymapConfig::merge(&global, &workspace)
}

/// Resolve the user's home directory without the `dirs` crate.
fn dirs_home() -> PathBuf {
    std::env::var("HOME")
        .ok()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Returns `true` if `path` lives inside the meow config ecosystem:
/// `~/.config/meow/` (global) or `<root>/.meow/` (workspace).
pub fn is_meow_config_path(path: &Path, root_dir: Option<&Path>) -> bool {
    // Global config dir: ~/.config/meow/
    if let Some(global_dir) = global_config_path().parent()
        && let Ok(canonical) = path.canonicalize()
        && let Ok(global_canonical) = global_dir.canonicalize()
        && canonical.starts_with(&global_canonical)
    {
        return true;
    }
    // Workspace config dir: <root>/.meow/
    if let Some(root) = root_dir {
        let meow_dir = root.join(MEOW_DIR);
        if let Ok(canonical) = path.canonicalize()
            && let Ok(meow_canonical) = meow_dir.canonicalize()
            && canonical.starts_with(&meow_canonical)
        {
            return true;
        }
    }
    false
}
