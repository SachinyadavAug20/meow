//! Pure external file-change detection for all open buffers.
//!
//! Tracks each open buffer's last-known `(mtime, byte_len)` and detects when
//! the file on disk has been modified or deleted by an external tool (git
//! checkout, cargo fmt, an AI coding agent, etc.). Pure Rust: no `gpui`,
//! no `tokio`, no I/O beyond a single `std::fs::metadata` stat per buffer.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::SystemTime;

use meow_core::{Buffer, BufferId};

/// The kind of external change detected for a buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    /// The file on disk differs from the buffer's last-known disk state.
    Modified,
    /// The file no longer exists on disk.
    Deleted,
}

/// Snapshot of a buffer's disk state captured at open/save time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferFileState {
    pub path: PathBuf,
    pub mtime: Option<SystemTime>,
    pub byte_len: Option<u64>,
}

/// Pure detector: inspects each buffer's file on disk and reports which have
/// changed externally. Does not mutate any buffer — the caller decides how to
/// handle clean vs. dirty buffers.
pub fn detect_changes(buffers: &[&Buffer]) -> Vec<(BufferId, ChangeKind)> {
    let mut out: Vec<(BufferId, ChangeKind)> = Vec::new();
    for buf in buffers {
        let Some(path) = &buf.path else {
            continue;
        };
        match std::fs::metadata(path) {
            Ok(_) => {
                if buf.disk_changed() {
                    out.push((buf.id, ChangeKind::Modified));
                }
            }
            Err(_) => {
                // File deleted on disk.
                out.push((buf.id, ChangeKind::Deleted));
            }
        }
    }
    out
}

/// Holds the last-known disk state for every tracked buffer, so callers can
/// detect changes across frames without re-statting from scratch.
#[derive(Debug, Default, Clone)]
pub struct FileChangeDetector {
    states: HashMap<BufferId, BufferFileState>,
}

impl FileChangeDetector {
    /// Record the current disk state for a buffer (called on open/save).
    pub fn record(&mut self, buf: &Buffer) {
        let Some(path) = &buf.path else {
            return;
        };
        let metadata = std::fs::metadata(path).ok();
        self.states.insert(
            buf.id,
            BufferFileState {
                path: path.clone(),
                mtime: metadata.as_ref().and_then(|m| m.modified().ok()),
                byte_len: metadata.as_ref().map(|m| m.len()),
            },
        );
    }

    /// Check each tracked buffer against its recorded state, returning those
    /// that changed (modified or deleted) since last recorded.
    pub fn check(&mut self, buffers: &[&Buffer]) -> Vec<(BufferId, ChangeKind)> {
        let mut changed: Vec<(BufferId, ChangeKind)> = Vec::new();
        for buf in buffers {
            let Some(path) = &buf.path else {
                continue;
            };
            let prev = self.states.get(&buf.id);
            let metadata = std::fs::metadata(path);
            match metadata {
                Ok(m) => {
                    let mtime = m.modified().ok();
                    let len = m.len();
                    let differs = prev.is_none_or(|p| p.mtime != mtime || p.byte_len != Some(len));
                    if differs {
                        changed.push((buf.id, ChangeKind::Modified));
                    }
                    self.states.insert(
                        buf.id,
                        BufferFileState {
                            path: path.clone(),
                            mtime,
                            byte_len: Some(len),
                        },
                    );
                }
                Err(_) => {
                    if prev.is_some() {
                        changed.push((buf.id, ChangeKind::Deleted));
                    }
                    self.states.remove(&buf.id);
                }
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_file(name: &str) -> std::path::PathBuf {
        let p =
            std::env::temp_dir().join(format!("meow_file_watch_{}_{}", std::process::id(), name));
        let _ = fs::remove_file(&p);
        p
    }

    #[test]
    fn detects_modified_file() {
        let path = temp_file("modified.txt");
        fs::write(&path, "v1").unwrap();
        let mut buf = Buffer::empty();
        buf.path = Some(path.clone());
        let meta = fs::metadata(&path).unwrap();
        buf.set_disk_mtime(meta.modified().unwrap());
        buf.set_disk_len(meta.len());
        fs::write(&path, "v2").unwrap();
        let changed = detect_changes(&[&buf]);
        assert_eq!(changed, vec![(buf.id, ChangeKind::Modified)]);
    }

    #[test]
    fn detects_deleted_file() {
        let path = temp_file("deleted.txt");
        fs::write(&path, "v1").unwrap();
        let mut buf = Buffer::empty();
        buf.path = Some(path.clone());
        let meta = fs::metadata(&path).unwrap();
        buf.set_disk_mtime(meta.modified().unwrap());
        buf.set_disk_len(meta.len());
        fs::remove_file(&path).unwrap();
        let changed = detect_changes(&[&buf]);
        assert_eq!(changed, vec![(buf.id, ChangeKind::Deleted)]);
    }

    #[test]
    fn unchanged_file_not_reported() {
        let path = temp_file("unchanged.txt");
        fs::write(&path, "v1").unwrap();
        let mut buf = Buffer::empty();
        buf.path = Some(path.clone());
        let meta = fs::metadata(&path).unwrap();
        buf.set_disk_mtime(meta.modified().unwrap());
        buf.set_disk_len(meta.len());
        let changed = detect_changes(&[&buf]);
        assert!(changed.is_empty());
    }

    #[test]
    fn detector_records_and_checks() {
        let path = temp_file("detector.txt");
        fs::write(&path, "v1").unwrap();
        let mut buf = Buffer::empty();
        buf.path = Some(path.clone());
        let mut det = FileChangeDetector::default();
        det.record(&buf);
        fs::write(&path, "v2").unwrap();
        let changed = det.check(&[&buf]);
        assert_eq!(changed, vec![(buf.id, ChangeKind::Modified)]);
    }
}
