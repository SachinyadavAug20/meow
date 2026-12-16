use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Background-thread workspace file index with parallel walking and
/// cancellation support.
///
/// Walks the workspace once on a background thread (using `std::thread::spawn`
/// for parallel directory descent) and caches the resulting file list. The
/// fuzzy file finder (`Ctrl+p`) can then read the index in O(1) without ever
/// stalling the UI thread or touching the filesystem during `render()`.
///
/// Call `refresh_index()` when files are created/deleted/renamed in the
/// Explorer to rebuild the cache.
#[derive(Clone, Default)]
pub struct WorkspaceIndex {
    inner: Arc<Mutex<IndexInner>>,
    /// Cancellation token shared with in-flight walk tasks. Setting this to
    /// `true` causes the current walk to abort as soon as possible.
    cancelled: Arc<AtomicBool>,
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

    /// Spawn a background thread to walk `root` and populate the index using
    /// parallel directory traversal.
    pub fn build_index(root: &Path) -> Self {
        let index = Self::default();
        let inner = index.inner.clone();
        let cancelled = index.cancelled.clone();
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            let mut files: Vec<PathBuf> = Vec::new();
            walk_dir_parallel(&root, &mut files, cancelled.clone());
            if cancelled.load(Ordering::Relaxed) {
                return; // Aborted — don't publish stale partial results.
            }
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

    /// Signal that any in-flight walk should abort. Safe to call from any
    /// thread; the walk checks this flag at each directory level.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    /// Reset the cancellation token so a new walk can proceed.
    pub fn reset_cancel(&self) {
        self.cancelled.store(false, Ordering::Relaxed);
    }

    /// Trigger a rebuild of the index on a background thread (with parallel
    /// walking). Any prior in-flight walk is cancelled first.
    pub fn refresh_index(&self, root: &Path) {
        self.cancel();
        self.reset_cancel();
        let inner = self.inner.clone();
        let cancelled = self.cancelled.clone();
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            let mut files: Vec<PathBuf> = Vec::new();
            walk_dir_parallel(&root, &mut files, cancelled.clone());
            if cancelled.load(Ordering::Relaxed) {
                return;
            }
            files.sort();
            files.dedup();
            if let Ok(mut guard) = inner.lock() {
                guard.files = files;
                guard.ready = true;
            }
        });
    }
}

/// Parallel directory walk using `std::thread::spawn` for sub-directory
/// descent. Each sub-directory is walked on its own thread; results are
/// joined and merged into `out`. Checks `cancelled` at each directory level.
fn walk_dir_parallel(dir: &Path, out: &mut Vec<PathBuf>, cancelled: Arc<AtomicBool>) {
    if cancelled.load(Ordering::Relaxed) {
        return;
    }
    let read_dir = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    let mut entries: Vec<_> = read_dir.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());

    // Partition into sub-directories (for parallel descent) and files.
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for entry in &entries {
        if cancelled.load(Ordering::Relaxed) {
            return;
        }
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
            subdirs.push(path);
        } else if meta.is_file() {
            out.push(path);
        }
    }

    // Recurse into sub-directories in parallel via std::thread::spawn.
    if !subdirs.is_empty() {
        let mut handles: Vec<std::thread::JoinHandle<Vec<PathBuf>>> = Vec::new();
        for subdir in subdirs {
            if cancelled.load(Ordering::Relaxed) {
                break;
            }
            let cancelled = cancelled.clone();
            handles.push(std::thread::spawn(move || {
                let mut files: Vec<PathBuf> = Vec::new();
                walk_dir_sequential(&subdir, &mut files, cancelled.clone());
                files
            }));
        }
        if !cancelled.load(Ordering::Relaxed) {
            for h in handles {
                if let Ok(mut files) = h.join() {
                    out.append(&mut files);
                }
            }
        }
    }
}

/// Sequential per-branch walk (called from within a thread). Collects files
/// under `dir` into `out`, checking `cancelled` at each directory level.
fn walk_dir_sequential(dir: &Path, out: &mut Vec<PathBuf>, cancelled: Arc<AtomicBool>) {
    if cancelled.load(Ordering::Relaxed) {
        return;
    }
    let read_dir = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    let mut entries: Vec<_> = read_dir.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for entry in &entries {
        if cancelled.load(Ordering::Relaxed) {
            return;
        }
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
            subdirs.push(path);
        } else if meta.is_file() {
            out.push(path);
        }
    }
    for subdir in &subdirs {
        if cancelled.load(Ordering::Relaxed) {
            return;
        }
        walk_dir_sequential(subdir, out, cancelled.clone());
    }
}

/// Names skipped when scanning directories.
const IGNORED: &[&str] = &[".git", "target", "node_modules", ".DS_Store", "tmp_qa"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_not_ready() {
        let idx = WorkspaceIndex::new();
        assert!(!idx.is_ready());
        assert!(idx.files().is_empty());
    }

    #[test]
    fn cancel_and_reset() {
        let idx = WorkspaceIndex::new();
        assert!(!idx.cancelled.load(Ordering::Relaxed));
        idx.cancel();
        assert!(idx.cancelled.load(Ordering::Relaxed));
        idx.reset_cancel();
        assert!(!idx.cancelled.load(Ordering::Relaxed));
    }
}
