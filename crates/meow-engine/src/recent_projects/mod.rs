//! Persistent MRU store for recently-opened projects/workspaces.
//!
//! Lives under `$XDG_STATE_HOME/meow/recent_projects.json` (default
//! `~/.local/state/meow/recent_projects.json`) — deliberately **never** inside
//! a workspace's `.meow/` directory. Entries are atomic (temp file + rename)
//! and the file is written with `0600` Unix permissions. The store holds up to
//! 20 canonical absolute paths, newest first, deduplicated, and prunes entries
//! whose directories no longer exist.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Maximum number of recent projects to keep.
const MAX_RECENT_PROJECTS: usize = 20;
/// Directory name under XDG_STATE_HOME.
const STATE_DIR: &str = "meow";
/// State file name.
const STATE_FILE: &str = "recent_projects.json";

/// One recently-opened project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentProject {
    /// Display name (usually the directory's basename).
    pub name: String,
    /// Canonical absolute path.
    pub path: PathBuf,
}

impl RecentProject {
    pub fn new(name: impl Into<String>, path: PathBuf) -> Self {
        Self {
            name: name.into(),
            path,
        }
    }
}

/// Serializable payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct RecentProjectsState {
    pub projects: Vec<RecentProject>,
}

/// The recent-projects store: loads from disk on construction, saves on demand.
pub struct RecentProjects {
    state: RecentProjectsState,
    path: PathBuf,
    dirty: bool,
}

impl RecentProjects {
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

    /// Default state file path.
    fn default_path() -> PathBuf {
        Self::xdg_state_home().join(STATE_DIR).join(STATE_FILE)
    }

    /// Construct a store for `path`, loading from disk if present.
    fn load_from(path: PathBuf) -> Self {
        let state = std::fs::read_to_string(&path)
            .ok()
            .and_then(|contents| serde_json::from_str::<RecentProjectsState>(&contents).ok())
            .unwrap_or_default();
        Self {
            state,
            path,
            dirty: false,
        }
    }

    /// Load the default store from `$XDG_STATE_HOME/meow/recent_projects.json`.
    pub fn load() -> Self {
        Self::load_from(Self::default_path())
    }

    /// All recent projects, newest first.
    pub fn projects(&self) -> &[RecentProject] {
        &self.state.projects
    }

    /// Record `path` as recently opened: move to front (dedup), cap at
    /// `MAX_RECENT_PROJECTS`, prune deleted directories, mark dirty.
    pub fn record(&mut self, path: &Path) {
        let canonical = match path.canonicalize() {
            Ok(c) => c,
            Err(_) => return,
        };
        let name = canonical
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("project")
            .to_string();
        // Remove any existing entry for this path, then push to front.
        self.state.projects.retain(|p| p.path != canonical);
        self.state
            .projects
            .insert(0, RecentProject::new(name, canonical.clone()));
        self.state.projects.truncate(MAX_RECENT_PROJECTS);
        // Prune entries whose directories no longer exist.
        self.state.projects.retain(|p| p.path.is_dir());
        self.dirty = true;
    }

    /// Remove entries whose directories no longer exist, marking dirty.
    pub fn prune_deleted(&mut self) {
        let before = self.state.projects.len();
        self.state.projects.retain(|p| p.path.is_dir());
        if self.state.projects.len() != before {
            self.dirty = true;
        }
    }

    /// Persist to disk if dirty. Atomic temp-file + rename; `0600` Unix
    /// permissions. Never panics.
    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        let dir = match self.path.parent() {
            Some(d) => d,
            None => return,
        };
        let _ = std::fs::create_dir_all(dir);
        let contents = match serde_json::to_string_pretty(&self.state) {
            Ok(c) => c,
            Err(_) => return,
        };
        let mut tmp = self.path.with_extension("tmp.meow");
        tmp.set_file_name(format!(
            ".{}.{}.tmp",
            self.path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("recent_projects"),
            std::process::id()
        ));
        if std::fs::write(&tmp, contents).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return;
        }
        // Restrict to owner read/write on Unix.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
        }
        if std::fs::rename(&tmp, &self.path).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return;
        }
        self.dirty = false;
    }

    /// Number of tracked projects.
    pub fn len(&self) -> usize {
        self.state.projects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.state.projects.is_empty()
    }
}

impl Default for RecentProjects {
    fn default() -> Self {
        Self::load()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "meow-recent-projects-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn record_dedups_and_caps() {
        let dir = temp_dir("dedup");
        for i in 0..25 {
            fs::create_dir_all(dir.join(format!("proj{i}"))).unwrap();
        }
        let mut store = RecentProjects::load_from(dir.join("rp.json"));
        for i in 0..25 {
            store.record(&dir.join(format!("proj{i}")));
        }
        assert_eq!(store.len(), MAX_RECENT_PROJECTS);
        // Newest first: proj24 recorded last -> front.
        assert_eq!(store.projects()[0].name, "proj24");
        // Re-recording proj24 moves it to front (no duplicate).
        store.record(&dir.join("proj24"));
        let count: usize = store
            .projects()
            .iter()
            .filter(|p| p.name == "proj24")
            .count();
        assert_eq!(count, 1);
        store.save();
        // Reload and confirm persistence + dedup.
        let reloaded = RecentProjects::load_from(dir.join("rp.json"));
        assert_eq!(reloaded.len(), MAX_RECENT_PROJECTS);
        assert_eq!(reloaded.projects()[0].name, "proj24");
    }

    #[test]
    fn prune_deleted_removes_missing() {
        let dir = temp_dir("prune");
        fs::create_dir_all(dir.join("keep")).unwrap();
        fs::create_dir_all(dir.join("gone")).unwrap();
        fs::remove_dir_all(dir.join("gone")).unwrap();
        let mut store = RecentProjects::load_from(dir.join("rp.json"));
        store.record(&dir.join("keep"));
        // Recording a path that no longer exists is pruned immediately.
        store.record(&dir.join("gone"));
        assert_eq!(store.len(), 1);
        store.prune_deleted();
        assert_eq!(store.len(), 1);
        assert_eq!(store.projects()[0].name, "keep");
    }
}
