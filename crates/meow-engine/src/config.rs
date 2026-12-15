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

use meow_core::config::{AppConfig, merge};
use std::path::{Path, PathBuf};

/// Directory name for per-workspace configuration (like `.vscode/`).
pub const MEOW_DIR: &str = ".meow";
/// Config file name.
pub const CONFIG_FILE: &str = "config.toml";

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

/// Write a config TOML string to a path, creating parent directories as needed.
/// Returns an error if the write fails.
pub fn write_config(path: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, contents)
}

/// Resolve the user's home directory without the `dirs` crate.
fn dirs_home() -> PathBuf {
    std::env::var("HOME")
        .ok()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
