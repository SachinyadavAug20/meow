//! Crash-safe workspace session persistence.
//!
//! Sessions are stored under the XDG state directory
//! (`$XDG_STATE_HOME/meow/sessions/<workspace_hash>.json`) — **never** inside
//! the project folder, preserving the lazy `.meow/` rule. Writes use an
//! atomic temp-sibling write + rename so a crash mid-write never leaves a
//! half-written session file.
//!
//! Pure `std` + `serde` + `serde_json`: zero GUI, zero async. All functions
//! are side-effecting file operations; callers own scheduling.

use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

/// Schema version, bumped whenever the shape changes.
pub const SESSION_VERSION: u32 = 2;

/// One open editor tab: its workspace-relative path plus the cursor and scroll
/// position to restore on next launch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedTab {
    /// Path relative to the workspace root (e.g. `crates/meow-ui/src/view.rs`).
    pub rel_path: String,
    /// Whether the tab is pinned (kept open across workspace switches).
    pub pinned: bool,
    /// 0-based cursor line.
    pub cursor_line: usize,
    /// 0-based cursor column (character column).
    pub cursor_col: usize,
    /// 0-based scroll row (viewport top line).
    pub scroll_row: usize,
}

/// The on-disk shape of a session file.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WorkspaceSessionFile {
    /// Schema version.
    pub version: u32,
    /// Index of the active tab in `tabs`.
    pub active_tab: usize,
    /// Fraction of editor width for the primary split pane (`[0.0, 1.0]`).
    pub split_ratio: f32,
    /// Relative path of the secondary split pane's active file, if any.
    pub secondary_active_file: Option<String>,
    /// Whether the explorer sidebar was open.
    pub sidebar_open: bool,
    /// Explorer sidebar width in px.
    pub sidebar_width: f32,
    /// Whether the bottom drawer was open.
    pub drawer_open: bool,
    /// Bottom drawer height in px.
    pub drawer_height: f32,
    /// Open tabs in order.
    pub tabs: Vec<SavedTab>,
}

impl WorkspaceSessionFile {
    /// XDG state directory holding all session files (`$XDG_STATE_HOME/meow/sessions`).
    pub fn sessions_dir() -> PathBuf {
        let state_home = std::env::var("XDG_STATE_HOME")
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var("HOME")
                    .ok()
                    .map(|h| PathBuf::from(h).join(".local").join("state"))
                    .unwrap_or_else(|| PathBuf::from("."))
            });
        state_home.join("meow").join("sessions")
    }

    /// Hash the workspace root into a hex string used as the session file name.
    fn workspace_hash(root: &Path) -> String {
        let mut hasher = DefaultHasher::new();
        root.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }

    /// Path to the session file for `root`.
    pub fn session_path(root: &Path) -> PathBuf {
        Self::sessions_dir().join(format!("{}.json", Self::workspace_hash(root)))
    }
}

/// Atomically write `state` to the session file for `root` under `dir`.
///
/// Creates `dir` if needed, writes to a sibling temp file, then renames over
/// the session file so a crash mid-write never leaves a half-written file.
fn save_workspace_session_in(
    dir: &Path,
    root: &Path,
    state: &WorkspaceSessionFile,
) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("failed to create sessions dir: {e}"))?;

    let target = session_path_in(dir, root);
    let temp = dir.join(format!(
        ".{}.session.tmp.{}",
        workspace_hash(root),
        std::process::id()
    ));
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| format!("failed to serialize session: {e}"))?;
    std::fs::write(&temp, json).map_err(|e| format!("failed to write session temp file: {e}"))?;
    std::fs::rename(&temp, &target)
        .map_err(|e| format!("failed to rename session file into place: {e}"))?;
    Ok(())
}

/// Load the session file for `root` under `dir`, returning `None` if missing
/// or malformed (never propagates a parse error to the caller).
fn load_workspace_session_in(dir: &Path, root: &Path) -> Option<WorkspaceSessionFile> {
    let path = session_path_in(dir, root);
    let content = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str(&content).ok()
}

/// Session file path for `root` under `dir`.
fn session_path_in(dir: &Path, root: &Path) -> PathBuf {
    dir.join(format!("{}.json", workspace_hash(root)))
}

/// Hash the workspace root into a hex string used as the session file name.
fn workspace_hash(root: &Path) -> String {
    let mut hasher = DefaultHasher::new();
    root.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

/// XDG state directory holding all session files (`$XDG_STATE_HOME/meow/sessions`).
pub fn sessions_dir() -> PathBuf {
    let state_home = std::env::var("XDG_STATE_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local").join("state"))
                .unwrap_or_else(|| PathBuf::from("."))
        });
    state_home.join("meow").join("sessions")
}

/// Path to the session file for `root` in the XDG sessions dir.
pub fn session_path(root: &Path) -> PathBuf {
    session_path_in(&sessions_dir(), root)
}

/// Atomically write `state` to the session file for `root`.
pub fn save_workspace_session(root: &Path, state: &WorkspaceSessionFile) -> Result<(), String> {
    save_workspace_session_in(&sessions_dir(), root, state)
}

/// Load the session file for `root`, returning `None` if missing or malformed
/// (never propagates a parse error to the caller).
pub fn load_workspace_session(root: &Path) -> Option<WorkspaceSessionFile> {
    load_workspace_session_in(&sessions_dir(), root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    /// Unique temp dir per test so parallel runs never collide and we don't
    /// touch the user's real XDG state dir.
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

    fn state_for_test() -> WorkspaceSessionFile {
        WorkspaceSessionFile {
            version: SESSION_VERSION,
            active_tab: 1,
            split_ratio: 0.6,
            secondary_active_file: Some("src/main.rs".into()),
            sidebar_open: true,
            sidebar_width: 300.0,
            drawer_open: false,
            drawer_height: 150.0,
            tabs: vec![
                SavedTab {
                    rel_path: "src/lib.rs".into(),
                    pinned: true,
                    cursor_line: 10,
                    cursor_col: 4,
                    scroll_row: 0,
                },
                SavedTab {
                    rel_path: "src/main.rs".into(),
                    pinned: false,
                    cursor_line: 3,
                    cursor_col: 0,
                    scroll_row: 2,
                },
            ],
        }
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = temp_dir();
        let root = std::env::temp_dir().join(format!(
            "meow-session-root-{}-{}",
            std::process::id(),
            COUNTER.load(Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let state = state_for_test();
        save_workspace_session_in(&dir, &root, &state).unwrap();
        let loaded = load_workspace_session_in(&dir, &root).expect("session should load");
        assert_eq!(loaded, state);
        assert!(session_path_in(&dir, &root).exists());
        // File lives under the sessions dir, NOT under <root>/.meow/.
        assert!(!root.join(".meow").exists());
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_missing_file_returns_none() {
        let dir = temp_dir();
        let root = std::env::temp_dir().join("meow-session-root-missing");
        assert!(load_workspace_session_in(&dir, &root).is_none());
    }

    #[test]
    fn load_corrupt_json_returns_none() {
        let dir = temp_dir();
        let root = std::env::temp_dir().join("meow-session-root-corrupt");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(session_path_in(&dir, &root), "{ not valid json {{").unwrap();
        assert!(load_workspace_session_in(&dir, &root).is_none());
    }

    #[test]
    fn active_tab_clamps_into_range_on_restore() {
        let dir = temp_dir();
        let root = std::env::temp_dir().join("meow-session-root-clamp");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let mut state = state_for_test();
        state.active_tab = 999;
        save_workspace_session_in(&dir, &root, &state).unwrap();
        let loaded = load_workspace_session_in(&dir, &root).unwrap();
        assert_eq!(loaded.active_tab, 999);
        assert!(loaded.active_tab >= loaded.tabs.len());
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn session_file_is_json_object() {
        let dir = temp_dir();
        let root = std::env::temp_dir().join("meow-session-root-json");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let state = WorkspaceSessionFile::default();
        save_workspace_session_in(&dir, &root, &state).unwrap();
        let content = std::fs::read_to_string(session_path_in(&dir, &root)).unwrap();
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
        assert!(keys.contains("split_ratio"));
        assert!(keys.contains("sidebar_open"));
        assert!(keys.contains("tabs"));
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
