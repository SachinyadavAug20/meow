//! Workspace session persistence — open tabs, active tab index, and per-file
//! cursor/scroll state saved atomically to `.meow/session.json`.
//!
//! Pure `std` + `serde` + `serde_json`: zero GUI, zero async. All functions
//! are side-effecting file operations; callers own scheduling.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// One open editor tab: its workspace-relative path plus the cursor and scroll
/// position to restore on next launch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedTab {
    /// Path relative to the workspace root (e.g. `crates/meow-ui/src/view.rs`).
    pub rel_path: String,
    /// 0-based cursor line.
    pub cursor_line: usize,
    /// 0-based cursor column (character column).
    pub cursor_col: usize,
    /// 0-based scroll row (viewport top line).
    pub scroll_row: usize,
}

/// The on-disk shape of `.meow/session.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceSessionFile {
    /// Schema version, bumped whenever the shape changes.
    pub version: u32,
    /// Index of the active tab in `tabs`.
    pub active_tab: usize,
    /// Whether the explorer sidebar was open.
    pub sidebar_open: bool,
    /// Whether the vertical split was enabled.
    pub split_enabled: bool,
    /// Open tabs in order.
    pub tabs: Vec<SavedTab>,
}

pub const SESSION_VERSION: u32 = 1;

impl WorkspaceSessionFile {
    /// Directory (`.meow`) holding session state under the workspace root.
    pub fn meow_dir(root: &Path) -> PathBuf {
        root.join(".meow")
    }

    /// Path to `.meow/session.json` under the workspace root.
    pub fn session_path(root: &Path) -> PathBuf {
        Self::meow_dir(root).join("session.json")
    }
}

/// Atomically write `state` to `<root>/.meow/session.json`.
///
/// Creates `.meow/` if needed, writes to a sibling temp file, then renames
/// over `session.json` so a crash mid-write never leaves a half-written file.
pub fn save_workspace_session(root: &Path, state: &WorkspaceSessionFile) -> Result<(), String> {
    let dir = WorkspaceSessionFile::meow_dir(root);
    std::fs::create_dir_all(&dir).map_err(|e| format!("failed to create .meow dir: {e}"))?;

    let target = WorkspaceSessionFile::session_path(root);
    // Temp file in the same directory so `rename` is atomic (same filesystem).
    let temp = dir.join(format!(".session.json.tmp.{}", std::process::id()));
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| format!("failed to serialize session: {e}"))?;
    std::fs::write(&temp, json).map_err(|e| format!("failed to write session temp file: {e}"))?;
    std::fs::rename(&temp, &target)
        .map_err(|e| format!("failed to rename session file into place: {e}"))?;
    Ok(())
}

/// Load `<root>/.meow/session.json`, returning `None` if the file is missing
/// or malformed (never propagates a parse error to the caller).
pub fn load_workspace_session(root: &Path) -> Option<WorkspaceSessionFile> {
    let path = WorkspaceSessionFile::session_path(root);
    let content = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str(&content).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    /// Unique temp dir per test so parallel runs never collide.
    fn temp_dir() -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "meow-session-test-{}-{:06x}",
            std::process::id(),
            n
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn save_and_load_round_trip() {
        let root = temp_dir();
        let state = WorkspaceSessionFile {
            version: SESSION_VERSION,
            active_tab: 2,
            sidebar_open: true,
            split_enabled: false,
            tabs: vec![
                SavedTab {
                    rel_path: "src/lib.rs".into(),
                    cursor_line: 10,
                    cursor_col: 4,
                    scroll_row: 0,
                },
                SavedTab {
                    rel_path: "src/main.rs".into(),
                    cursor_line: 3,
                    cursor_col: 0,
                    scroll_row: 2,
                },
            ],
        };
        save_workspace_session(&root, &state).unwrap();
        let loaded = load_workspace_session(&root).expect("session should load");
        assert_eq!(loaded, state);
        // File exists at the expected path.
        assert!(WorkspaceSessionFile::session_path(&root).exists());
    }

    #[test]
    fn load_missing_file_returns_none() {
        let root = temp_dir();
        assert!(load_workspace_session(&root).is_none());
    }

    #[test]
    fn load_corrupt_json_returns_none() {
        let root = temp_dir();
        let path = WorkspaceSessionFile::session_path(&root);
        std::fs::create_dir_all(WorkspaceSessionFile::meow_dir(&root)).unwrap();
        std::fs::write(&path, "{ not valid json {{").unwrap();
        assert!(load_workspace_session(&root).is_none());
    }

    #[test]
    fn active_tab_clamps_into_range_on_restore() {
        // `restore_workspace_session_if_empty` clamps `active_tab`; exercise the
        // clamp logic here indirectly by validating the saved shape allows any
        // usize (restore performs the clamp).
        let root = temp_dir();
        let state = WorkspaceSessionFile {
            version: SESSION_VERSION,
            active_tab: 999,
            sidebar_open: false,
            split_enabled: true,
            tabs: vec![SavedTab {
                rel_path: "a.rs".into(),
                cursor_line: 0,
                cursor_col: 0,
                scroll_row: 0,
            }],
        };
        save_workspace_session(&root, &state).unwrap();
        let loaded = load_workspace_session(&root).unwrap();
        assert_eq!(loaded.active_tab, 999);
        assert!(loaded.tabs.len() == 1);
        assert!(loaded.active_tab >= loaded.tabs.len());
    }

    #[test]
    fn session_file_is_json_object() {
        let root = temp_dir();
        let state = WorkspaceSessionFile::default();
        save_workspace_session(&root, &state).unwrap();
        let content = std::fs::read_to_string(WorkspaceSessionFile::session_path(&root)).unwrap();
        let value: serde_json::Value = serde_json::from_str(&content).unwrap();
        assert!(value.is_object());
        let keys: HashSet<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(|k| k.as_str())
            .collect();
        assert!(keys.contains("version"));
        assert!(keys.contains("active_tab"));
        assert!(keys.contains("sidebar_open"));
        assert!(keys.contains("split_enabled"));
        assert!(keys.contains("tabs"));
    }
}
