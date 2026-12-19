//! XDG ephemeral session state store.
//!
//! Persists personal, non-repo session state to
//! `$XDG_STATE_HOME/meow/state.toml` (default `~/.local/state/meow/state.toml`)
//! — **never** inside `<workspace>/.meow/`. The `.meow/` directory is created
//! only when the user explicitly runs `:meow init` / `Config: Init Workspace
//! .meow/`; this store is for the user's personal session data.
//!
//! Tracks a real MRU `recent_files` list (up to 15, deduplicated, pruned if
//! deleted on disk) and `last_workspace`. Saved cleanly on file open / exit,
//! never panics on read-only or missing directories.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Directory name under XDG_STATE_HOME.
pub const STATE_DIR: &str = "meow";
/// State file name.
pub const STATE_FILE: &str = "state.toml";
/// Maximum number of recent files to keep.
const MAX_RECENT_FILES: usize = 15;

/// Serializable session state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionState {
    /// Most-recently-used files (newest first), up to MAX_RECENT_FILES.
    pub recent_files: Vec<PathBuf>,
    /// Last workspace root opened.
    pub last_workspace: Option<PathBuf>,
}

/// The state store: loads from disk on construction, saves on demand.
pub struct StateStore {
    state: SessionState,
    path: PathBuf,
    dirty: bool,
}

impl StateStore {
    /// Resolve the XDG state home, falling back to `~/.local/state`.
    fn xdg_state_home() -> PathBuf {
        std::env::var("XDG_STATE_HOME")
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var("HOME")
                    .ok()
                    .map(|h| PathBuf::from(h).join(".local").join("state"))
                    .unwrap_or_else(|| PathBuf::from("."))
            })
    }

    /// Default state file path: `$XDG_STATE_HOME/meow/state.toml`.
    pub fn default_path() -> PathBuf {
        Self::xdg_state_home().join(STATE_DIR).join(STATE_FILE)
    }

    /// Load state from disk, returning a fresh store if the file is absent or
    /// malformed. Never panics. Prunes entries whose files no longer exist.
    pub fn load() -> Self {
        let path = Self::default_path();
        let state = match std::fs::read_to_string(&path)
            .ok()
            .and_then(|contents| toml::from_str::<SessionState>(&contents).ok())
        {
            Some(mut s) => {
                s.recent_files.retain(|p| p.is_file());
                s
            }
            None => SessionState::default(),
        };
        Self {
            state,
            path,
            dirty: false,
        }
    }

    /// Create a store with a custom path (mainly for testing).
    pub fn with_path(path: PathBuf) -> Self {
        let state = match std::fs::read_to_string(&path)
            .ok()
            .and_then(|contents| toml::from_str::<SessionState>(&contents).ok())
        {
            Some(mut s) => {
                s.recent_files.retain(|p| p.is_file());
                s
            }
            None => SessionState::default(),
        };
        Self {
            state,
            path,
            dirty: false,
        }
    }

    /// Record that a file was opened: move it to the front of the MRU list,
    /// dedupe, prune to MAX_RECENT_FILES. Only tracks files that exist on disk.
    pub fn record_file_open(&mut self, path: &Path) {
        // Only track files that exist on disk.
        if !path.exists() {
            return;
        }

        // Prune missing paths from the existing list.
        self.state.recent_files.retain(|p| p.is_file());

        // Remove this path if already present (will be re-added at front).
        self.state.recent_files.retain(|p| p != path);

        // Insert at front.
        if let Ok(canonical) = path.canonicalize() {
            self.state.recent_files.insert(0, canonical);
        } else {
            self.state.recent_files.insert(0, path.to_path_buf());
        }

        // Clamp to max.
        self.state.recent_files.truncate(MAX_RECENT_FILES);
        self.dirty = true;
    }

    /// Record the last workspace root.
    pub fn record_workspace(&mut self, root: &Path) {
        self.state.last_workspace = Some(root.to_path_buf());
        self.dirty = true;
    }

    /// Returns the MRU recent files (newest first).
    pub fn recent_files(&self) -> &[PathBuf] {
        &self.state.recent_files
    }

    /// Returns the last workspace root.
    pub fn last_workspace(&self) -> Option<&Path> {
        self.state.last_workspace.as_deref()
    }

    /// Save state to disk if dirty. Never panics; errors are silently ignored
    /// (read-only filesystem, missing dirs, etc.).
    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        let _ = (|| -> std::io::Result<()> {
            if let Some(parent) = self.path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let contents = toml::to_string_pretty(&self.state)
                .map_err(|e| std::io::Error::other(e.to_string()))?;
            std::fs::write(&self.path, contents)?;
            Ok(())
        })();
        self.dirty = false;
    }

    /// Mark the store dirty so the next `save()` persists.
    pub fn set_dirty(&mut self) {
        self.dirty = true;
    }
}

impl Drop for StateStore {
    /// Save state cleanly on exit, never panicking.
    fn drop(&mut self) {
        // `save()` already swallows all errors, so this can't panic.
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("meow-state-test-{name}.toml"))
    }

    fn make_temp_file(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("meow-state-test-file-{name}"));
        let _ = std::fs::File::create(&p);
        p
    }

    #[test]
    fn recent_files_dedup_and_order() {
        let path = temp_path("dedup");
        let _ = std::fs::remove_file(&path);
        let mut store = StateStore::with_path(path.clone());

        let a = make_temp_file("a");
        let b = make_temp_file("b");
        store.record_file_open(&a);
        store.record_file_open(&b);
        store.record_file_open(&a); // dedupe: moves to front

        let files = store.recent_files();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0], a);
        assert_eq!(files[1], b);
        drop(store);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&a);
        let _ = std::fs::remove_file(&b);
    }

    #[test]
    fn recent_files_prunes_to_max() {
        let path = temp_path("prune");
        let _ = std::fs::remove_file(&path);
        let mut store = StateStore::with_path(path.clone());

        let mut files: Vec<PathBuf> = Vec::new();
        for i in 0..20 {
            let f = make_temp_file(&format!("prune{i}"));
            store.record_file_open(&f);
            files.push(f);
        }
        let recent = store.recent_files();
        assert!(recent.len() <= MAX_RECENT_FILES);
        // Newest first.
        assert_eq!(recent[0], files[19]);
        drop(store);
        let _ = std::fs::remove_file(&path);
        for f in &files {
            let _ = std::fs::remove_file(f);
        }
    }

    #[test]
    fn last_workspace_round_trip() {
        let path = temp_path("workspace");
        let _ = std::fs::remove_file(&path);
        let mut store = StateStore::with_path(path.clone());

        store.record_workspace(std::path::Path::new("/tmp/my-workspace"));
        assert_eq!(
            store.last_workspace().unwrap(),
            std::path::Path::new("/tmp/my-workspace")
        );
        drop(store);

        // Reload from disk.
        let reloaded = StateStore::with_path(path.clone());
        assert_eq!(
            reloaded.last_workspace().unwrap(),
            std::path::Path::new("/tmp/my-workspace")
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn missing_paths_are_not_added() {
        let path = temp_path("prune_missing");
        let _ = std::fs::remove_file(&path);
        let mut store = StateStore::with_path(path.clone());

        // Record a file that doesn't exist — it should NOT be added.
        store.record_file_open(std::path::Path::new("/nonexistent-file-12345.txt"));
        let files = store.recent_files();
        assert!(
            files.is_empty(),
            "missing path should not be added: {files:?}"
        );
        drop(store);
        let _ = std::fs::remove_file(&path);
    }
}
