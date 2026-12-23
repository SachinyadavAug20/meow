//! Persistent recent-workspaces store (`~/.config/meow/recent.json`).
//!
//! Pure Rust + `serde` + `serde_json`: zero GUI, zero async. Atomic writes via
//! temp file + rename so a crash mid-write never leaves a half-written store.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// One recently-opened workspace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecentWorkspace {
    /// Canonicalized absolute path to the workspace root.
    pub path: PathBuf,
    /// Human-readable project name (final path component).
    pub name: String,
    /// Seconds since the epoch of the most recent open.
    pub last_opened_secs: u64,
}

const MAX_RECENT: usize = 16;

/// Resolve the recent-workspaces store path:
/// `$XDG_CONFIG_HOME/meow/recent.json` or `~/.config/meow/recent.json`.
pub fn recent_file_path() -> Option<PathBuf> {
    let config_home = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs_home().join(".config"));
    let dir = config_home.join("meow");
    Some(dir.join("recent.json"))
}

/// Load recent workspaces from `path`, returning an empty vec if missing or
/// malformed (never propagates a parse error).
pub fn load_recent_from(path: &Path) -> Vec<RecentWorkspace> {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    serde_json::from_str::<Vec<RecentWorkspace>>(&content).unwrap_or_default()
}

/// Canonicalize `path`, falling back to `path` itself when canonicalization
/// fails (e.g. a not-yet-existing root).
fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Record `workspace` as most recent: dedupe by canonicalized path (moving any
/// existing entry to the front and refreshing its timestamp), cap at
/// [`MAX_RECENT`], and write atomically via temp file + rename.
pub fn record_recent_at(
    store_path: &Path,
    workspace: &Path,
) -> Result<Vec<RecentWorkspace>, String> {
    let canon = canonical(workspace);
    let name = workspace
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("workspace")
        .to_string();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut recents = load_recent_from(store_path);
    // Drop any existing entry for this workspace so it is re-inserted at the
    // front with a fresh timestamp.
    recents.retain(|r| canonical(&r.path) != canon);
    recents.insert(
        0,
        RecentWorkspace {
            path: canon.clone(),
            name,
            last_opened_secs: now,
        },
    );
    recents.truncate(MAX_RECENT);

    // Atomic write: temp file in the same directory, then rename.
    if let Some(parent) = store_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create recent-workspaces dir: {e}"))?;
    }
    let temp = store_path.with_extension("tmp");
    let json = serde_json::to_string_pretty(&recents)
        .map_err(|e| format!("failed to serialize recent workspaces: {e}"))?;
    std::fs::write(&temp, json).map_err(|e| format!("failed to write recent temp file: {e}"))?;
    std::fs::rename(&temp, store_path)
        .map_err(|e| format!("failed to rename recent file into place: {e}"))?;
    Ok(recents)
}

/// Load the default recent-workspaces store (see [`recent_file_path`]).
pub fn load_recent() -> Vec<RecentWorkspace> {
    match recent_file_path() {
        Some(path) => load_recent_from(&path),
        None => Vec::new(),
    }
}

/// Record `workspace` to the default recent-workspaces store.
pub fn record_recent(workspace: &Path) -> Result<Vec<RecentWorkspace>, String> {
    let path =
        recent_file_path().ok_or_else(|| "could not resolve recent-workspaces path".to_string())?;
    record_recent_at(&path, workspace)
}

/// Resolve the user's home directory without the `dirs` crate.
fn dirs_home() -> PathBuf {
    std::env::var("HOME")
        .ok()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn temp_dir() -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("meow-recent-test-{}-{:06x}", std::process::id(), n));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn record_dedupes_to_front_and_caps_at_sixteen() {
        let root = temp_dir();
        let mut paths = Vec::new();
        for i in 0..17u64 {
            let p = root.join(format!("ws{i}"));
            std::fs::create_dir_all(&p).unwrap();
            paths.push(p);
        }
        let store = root.join("recent.json");
        for p in &paths {
            record_recent_at(&store, p).unwrap();
        }
        let recents = load_recent_from(&store);
        assert_eq!(recents.len(), MAX_RECENT);
        assert_eq!(recents[0].path, canonical(&paths[16]));
        assert!(!recents.iter().any(|r| r.path == canonical(&paths[0])));
    }

    #[test]
    fn record_moves_existing_entry_to_front() {
        let root = temp_dir();
        let p = root.join("ws");
        std::fs::create_dir_all(&p).unwrap();
        let store = root.join("recent.json");
        record_recent_at(&store, &p).unwrap();
        let p2 = root.join("ws2");
        std::fs::create_dir_all(&p2).unwrap();
        record_recent_at(&store, &p2).unwrap();
        record_recent_at(&store, &p).unwrap();
        let recents = load_recent_from(&store);
        assert_eq!(recents[0].path, canonical(&p));
        assert_eq!(recents[1].path, canonical(&p2));
    }

    #[test]
    fn load_missing_file_returns_empty() {
        let root = temp_dir();
        let store = root.join("recent.json");
        assert!(load_recent_from(&store).is_empty());
    }

    #[test]
    fn load_corrupt_json_returns_empty() {
        let root = temp_dir();
        let store = root.join("recent.json");
        std::fs::create_dir_all(root.join(".meow")).unwrap();
        std::fs::write(&store, "{ not valid json {{").unwrap();
        assert!(load_recent_from(&store).is_empty());
    }

    #[test]
    fn recent_workspace_round_trip() {
        let root = temp_dir();
        let p = root.join("my-project");
        std::fs::create_dir_all(&p).unwrap();
        let store = root.join("recent.json");
        record_recent_at(&store, &p).unwrap();
        let loaded = load_recent_from(&store);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].path, canonical(&p));
        assert_eq!(loaded[0].name, "my-project");
    }
}
