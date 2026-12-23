//! Lightweight background workspace & git fingerprint watcher.
//!
//! Pure `std` — `std::fs`, `std::thread`, `std::sync::mpsc`. Zero new crate
//! deps. Polls `.git/HEAD`, `.git/index`, and workspace root mtime every 2s on
//! a single background OS thread and emits `WatchEvent`s only when the
//! corresponding mtime changes.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

/// Fingerprint of a workspace: mtimes of the root, `.git/HEAD`, and
/// `.git/index`. Zero for missing files (non-git directories).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkspaceFingerprint {
    pub root_mtime_ns: u128,
    pub git_head_mtime_ns: u128,
    pub git_index_mtime_ns: u128,
}

/// Event emitted when a watched fingerprint changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchEvent {
    TreeChanged,
    GitChanged,
}

/// Computes the current fingerprint for `root`.
pub fn compute_fingerprint(root: &Path) -> WorkspaceFingerprint {
    WorkspaceFingerprint {
        root_mtime_ns: mtime_ns(root),
        git_head_mtime_ns: mtime_ns(&root.join(".git/HEAD")),
        git_index_mtime_ns: mtime_ns(&root.join(".git/index")),
    }
}

/// mtime in nanoseconds, or 0 if the file is missing/unreadable.
fn mtime_ns(path: &Path) -> u128 {
    std::fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .map(|t| {
            t.duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        })
        .unwrap_or(0)
}

/// Background watcher. Spawns one thread that polls every 2s (in 200ms
/// slices so cancellation is responsive) and sends `WatchEvent`s on the
/// returned channel when fingerprints change. `Drop` stops the thread cleanly.
pub struct WorkspaceWatcher {
    _thread: Option<thread::JoinHandle<()>>,
    _cancel: Arc<AtomicBool>,
}

impl WorkspaceWatcher {
    /// Start watching `root`. Returns the watcher and an event receiver.
    pub fn spawn(root: &Path) -> (Self, std::sync::mpsc::Receiver<WatchEvent>) {
        let root = root.to_path_buf();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_clone = cancel.clone();
        let (tx, rx) = std::sync::mpsc::channel();

        let thread = thread::spawn(move || {
            let mut prev = compute_fingerprint(&root);

            while !cancel_clone.load(Ordering::Relaxed) {
                // Sleep in 200ms slices, up to 2s per poll cycle, so
                // cancellation responds within ~200ms.
                let mut slept = 0;
                while slept < 2000 && !cancel_clone.load(Ordering::Relaxed) {
                    thread::sleep(Duration::from_millis(200));
                    slept += 200;
                }
                if cancel_clone.load(Ordering::Relaxed) {
                    break;
                }

                let curr = compute_fingerprint(&root);
                if curr != prev {
                    if curr.root_mtime_ns != prev.root_mtime_ns {
                        let _ = tx.send(WatchEvent::TreeChanged);
                    }
                    if curr.git_head_mtime_ns != prev.git_head_mtime_ns
                        || curr.git_index_mtime_ns != prev.git_index_mtime_ns
                    {
                        let _ = tx.send(WatchEvent::GitChanged);
                    }
                    prev = curr;
                }
            }
        });

        (
            Self {
                _thread: Some(thread),
                _cancel: cancel,
            },
            rx,
        )
    }
}

impl Drop for WorkspaceWatcher {
    fn drop(&mut self) {
        self._cancel.store(true, Ordering::Relaxed);
        if let Some(handle) = self._thread.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::Duration;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "meow-fs-watcher-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn compute_fingerprint_detects_changes() {
        let dir = temp_dir("fingerprint");
        let before = compute_fingerprint(&dir);

        // Non-git dir: git mtimes are 0.
        assert_eq!(before.git_head_mtime_ns, 0);
        assert_eq!(before.git_index_mtime_ns, 0);
        assert!(before.root_mtime_ns > 0);

        // Touch a file → root mtime changes.
        fs::write(dir.join("file.txt"), "hello").unwrap();
        let after = compute_fingerprint(&dir);
        assert_ne!(after.root_mtime_ns, before.root_mtime_ns);
    }

    #[test]
    fn compute_fingerprint_git_dir() {
        let dir = temp_dir("gitdir");
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(dir.join(".git/index"), "binaryindexdata").unwrap();

        let fp = compute_fingerprint(&dir);
        assert!(fp.git_head_mtime_ns > 0);
        assert!(fp.git_index_mtime_ns > 0);
    }

    #[test]
    fn watcher_emits_tree_changed_on_file_create() {
        let dir = temp_dir("watcher_tree");
        let (watcher, rx) = WorkspaceWatcher::spawn(&dir);

        // Give the watcher a moment to establish its baseline.
        thread::sleep(Duration::from_millis(300));

        fs::write(dir.join("new_file.txt"), "data").unwrap();

        // Wait up to 3s for the event.
        let mut got = false;
        for _ in 0..30 {
            if rx.recv_timeout(Duration::from_millis(100)).ok() == Some(WatchEvent::TreeChanged) {
                got = true;
                break;
            }
        }
        assert!(got, "expected TreeChanged event");

        drop(watcher);
    }

    #[test]
    fn watcher_emits_git_changed_on_head_touch() {
        let dir = temp_dir("watcher_git");
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();

        let (_watcher, rx) = WorkspaceWatcher::spawn(&dir);
        thread::sleep(Duration::from_millis(300));

        // Modify HEAD mtime by rewriting it.
        fs::write(dir.join(".git/HEAD"), "ref: refs/heads/develop\n").unwrap();

        let mut got = false;
        for _ in 0..30 {
            if rx.recv_timeout(Duration::from_millis(100)).ok() == Some(WatchEvent::GitChanged) {
                got = true;
                break;
            }
        }
        assert!(got, "expected GitChanged event");
    }
}
