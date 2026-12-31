//! Pre-AI Workspace Checkpoints.
//!
//! Bounded in-memory ring (last 10 checkpoints) snapshotting the on-disk
//! contents of every file touched right before an AI `PendingDiff` /
//! multi-file edit applies. Pure `meow-engine` logic (zero `gpui`/`tokio`),
//! so the UI can snapshot before an edit and restore atomically afterwards.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A single checkpoint: a snapshot of file contents keyed by path.
#[derive(Debug, Clone, Default)]
pub struct CheckpointSnapshot {
    /// Monotonically increasing id assigned at snapshot time.
    pub id: u64,
    /// File contents at snapshot time (path -> UTF-8 text).
    pub files: HashMap<PathBuf, String>,
}

/// Bounded ring of the most recent checkpoints. When full, the oldest is
/// evicted to make room for the newest.
#[derive(Debug, Clone, Default)]
pub struct CheckpointRing {
    /// Checkpoints newest-first.
    items: Vec<CheckpointSnapshot>,
    next_id: u64,
}

const MAX_CHECKPOINTS: usize = 10;

impl CheckpointRing {
    pub fn new() -> Self {
        Self::default()
    }

    /// Snapshot the current on-disk contents of `files` and push it onto the
    /// ring, evicting the oldest entry when the ring is full. Returns the new
    /// checkpoint id, or `None` if no files were provided.
    pub fn snapshot<P: AsRef<Path> + Clone>(&mut self, files: &[P]) -> Option<u64> {
        if files.is_empty() {
            return None;
        }
        let mut snapshot = CheckpointSnapshot {
            id: self.next_id,
            ..Default::default()
        };
        for f in files {
            let path = f.as_ref().to_path_buf();
            let contents = std::fs::read_to_string(&path).unwrap_or_default();
            snapshot.files.insert(path, contents);
        }
        let id = snapshot.id;
        self.next_id = self.next_id.saturating_add(1);
        if self.items.len() >= MAX_CHECKPOINTS {
            self.items.pop(); // drop the oldest (last, since newest-first)
        }
        self.items.insert(0, snapshot);
        Some(id)
    }

    /// Returns the most recent checkpoint, if any.
    pub fn latest(&self) -> Option<&CheckpointSnapshot> {
        self.items.first()
    }

    /// Returns the checkpoint with the given id, if still retained.
    pub fn get(&self, id: u64) -> Option<&CheckpointSnapshot> {
        self.items.iter().find(|c| c.id == id)
    }

    /// Restore every file in checkpoint `id` to its snapshotted contents,
    /// writing atomically (temp sibling + rename). Returns the number of
    /// files restored.
    pub fn restore(&self, id: u64) -> Result<usize, String> {
        let snapshot = self
            .get(id)
            .ok_or_else(|| format!("checkpoint {id} not found"))?;
        let mut restored = 0usize;
        for (path, contents) in &snapshot.files {
            Self::write_file_atomic(path, contents)?;
            restored += 1;
        }
        Ok(restored)
    }

    /// Remove all checkpoints.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn count(&self) -> usize {
        self.items.len()
    }

    fn write_file_atomic(path: &Path, contents: &str) -> Result<(), String> {
        let tmp = path.with_extension("meow-checkpoint-tmp");
        std::fs::write(&tmp, contents).map_err(|e| format!("failed to write {path:?}: {e}"))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("failed to rename {path:?}: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_and_restore_round_trip() {
        let dir = std::env::temp_dir().join(format!("meow-ckpt-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.rs");
        let b = dir.join("b.rs");
        std::fs::write(&a, "original a").unwrap();
        std::fs::write(&b, "original b").unwrap();

        let mut ring = CheckpointRing::new();
        let id = ring.snapshot(&[a.clone(), b.clone()]).unwrap();
        assert_eq!(ring.count(), 1);

        // Mutate files.
        std::fs::write(&a, "changed a").unwrap();
        std::fs::write(&b, "changed b").unwrap();

        let restored = ring.restore(id).unwrap();
        assert_eq!(restored, 2);
        assert_eq!(std::fs::read_to_string(&a).unwrap(), "original a");
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "original b");
    }

    #[test]
    fn ring_evicts_oldest_when_full() {
        let dir = std::env::temp_dir().join(format!("meow-ckpt2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("f.rs");
        std::fs::write(&f, "v").unwrap();

        let mut ring = CheckpointRing::new();
        for i in 0..12 {
            std::fs::write(&f, format!("v{i}")).unwrap();
            ring.snapshot(std::slice::from_ref(&f));
        }
        assert_eq!(ring.count(), MAX_CHECKPOINTS);
        // Oldest evicted: only the last 10 ids retained.
        assert!(ring.get(0).is_none());
        assert!(ring.get(1).is_none());
        assert!(ring.get(2).is_some());
    }

    #[test]
    fn restore_missing_checkpoint_errors() {
        let ring = CheckpointRing::new();
        assert!(ring.restore(999).is_err());
    }
}
