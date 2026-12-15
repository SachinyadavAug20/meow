use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Background-thread workspace file index.
///
/// Walks the workspace once on a background thread and caches the resulting
/// file list in an `Arc<Mutex<Vec<PathBuf>>>`. The fuzzy file finder (`Ctrl+p`)
/// can then read the index in O(1) without ever stalling the UI thread or
/// touching the filesystem during `render()`.
///
/// Call `refresh_index()` when files are created/deleted/renamed in the
/// Explorer to rebuild the cache.
#[derive(Clone, Default)]
pub struct WorkspaceIndex {
    inner: Arc<Mutex<IndexInner>>,
}

#[derive(Default)]
struct IndexInner {
    files: Vec<PathBuf>,
    ready: bool,
}

impl WorkspaceIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Spawn a background thread to walk `root` and populate the index.
    pub fn build_index(root: &Path) -> Self {
        let index = Self::default();
        let inner = index.inner.clone();
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            let mut files: Vec<PathBuf> = Vec::new();
            walk_dir(&root, &mut files);
            files.sort();
            files.dedup();
            if let Ok(mut guard) = inner.lock() {
                guard.files = files;
                guard.ready = true;
            }
        });
        index
    }

    /// Returns the cached file list, or an empty vec until the background
    /// walk completes. Never blocks the UI thread for more than a mutex lock.
    pub fn files(&self) -> Vec<PathBuf> {
        self.inner
            .lock()
            .map(|g| g.files.clone())
            .unwrap_or_default()
    }

    pub fn is_ready(&self) -> bool {
        self.inner.lock().map(|g| g.ready).unwrap_or(false)
    }

    /// Trigger a rebuild of the index on a background thread.
    pub fn refresh_index(&self, root: &Path) {
        let inner = self.inner.clone();
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            let mut files: Vec<PathBuf> = Vec::new();
            walk_dir(&root, &mut files);
            files.sort();
            files.dedup();
            if let Ok(mut guard) = inner.lock() {
                guard.files = files;
                guard.ready = true;
            }
        });
    }
}

fn walk_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    let read_dir = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    let mut entries: Vec<_> = read_dir.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };
        if IGNORED.contains(&name) {
            continue;
        }
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            walk_dir(&path, out);
        } else if meta.is_file() {
            out.push(path);
        }
    }
}

/// Names skipped when scanning directories.
const IGNORED: &[&str] = &[".git", "target", "node_modules", ".DS_Store", "tmp_qa"];
