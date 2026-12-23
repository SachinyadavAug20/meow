//! Atomic undo stack for applied Luna diffs.
//!
//! Keeps a bounded history of pre-edit file contents so `Undo Last Edit` can
//! restore the exact bytes that were on disk before a live Luna edit was
//! applied. Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::path::{Path, PathBuf};

use crate::luna::engine::LunaEngine;
use meow_luna::tools::PendingDiff;

/// Truncate `s` to at most `n` chars on a UTF-8 boundary.
pub(crate) fn truncate(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// A tool result counts as successful unless it signals an error/rejection.
pub(crate) fn is_tool_result_ok(result: &str) -> bool {
    !result.starts_with("Error")
        && !result.starts_with("Rejected")
        && !result.starts_with("Apply failed")
        && !result.starts_with("Tool error")
        && !result.contains("panicked")
}

/// A snapshot of a file's contents immediately before a Luna edit was
/// applied, enabling atomic restoration.
#[derive(Debug, Clone)]
pub struct AppliedDiffBackup {
    /// Canonical workspace-relative path of the edited file.
    pub path: PathBuf,
    /// File content before the edit (empty if the file was newly created).
    pub before_content: String,
    /// `true` if the file already existed before the edit.
    pub existed: bool,
}

const UNDO_HISTORY_CAP: usize = 10;

/// Push a backup onto the history, dropping the oldest when full.
pub(crate) fn record_backup(history: &mut Vec<AppliedDiffBackup>, backup: AppliedDiffBackup) {
    if history.len() >= UNDO_HISTORY_CAP {
        history.remove(0);
    }
    history.push(backup);
}

/// Read `path` from disk, returning `(contents, existed)`.
pub(crate) fn snapshot_file(path: &Path) -> (String, bool) {
    match std::fs::read_to_string(path) {
        Ok(content) => (content, true),
        Err(_) => (String::new(), false),
    }
}

/// Record an undo backup for a `PendingDiff` that is about to be accepted,
/// snapshotting its pre-edit bytes from disk.
pub(crate) fn record_accept_backup(history: &mut Vec<AppliedDiffBackup>, diff: &PendingDiff) {
    let (before_content, existed) = snapshot_file(&diff.path);
    record_backup(
        history,
        AppliedDiffBackup {
            path: diff.path.clone(),
            before_content,
            existed,
        },
    );
}

impl LunaEngine {
    /// Whether there is an applied edit available to undo.
    pub fn can_undo_edit(&self) -> bool {
        !self.applied_diff_history.is_empty()
    }

    /// The filename of the most recently applied edit, if any.
    pub fn last_edited_filename(&self) -> Option<String> {
        self.applied_diff_history.last().and_then(|b| {
            b.path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
        })
    }

    /// Atomically restore the most recently applied edit's pre-edit contents.
    /// Returns the restored path.
    pub fn undo_last_edit(&mut self) -> Result<PathBuf, String> {
        let backup = self
            .applied_diff_history
            .pop()
            .ok_or_else(|| "no edit to undo".to_string())?;

        // Validate the path stays inside the workspace root.
        let root = self.tool_executor.root_path();
        let target = backup
            .path
            .canonicalize()
            .unwrap_or_else(|_| root.join(&backup.path));
        if !target.starts_with(root) {
            return Err(format!(
                "refusing to undo outside workspace root: {}",
                backup.path.display()
            ));
        }

        if backup.existed {
            // Atomic restore: write temp file in the same dir, then rename.
            let file_name = backup
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let temp = backup
                .path
                .with_file_name(format!(".{file_name}.meow-undo-temp"));
            std::fs::write(&temp, &backup.before_content)
                .map_err(|e| format!("failed to write undo temp: {e}"))?;
            std::fs::rename(&temp, &backup.path)
                .map_err(|e| format!("failed to restore undo: {e}"))?;
        } else {
            // Newly created file: remove it.
            let _ = std::fs::remove_file(&backup.path);
        }

        Ok(backup.path)
    }

    /// Apply `diff` to disk after recording an undo backup, then delegate to
    /// the scoped tool executor.
    pub fn apply_pending_diff_recorded(
        &mut self,
        agent_id: u64,
        diff: &PendingDiff,
    ) -> meow_luna::tools::ExecutorResult<()> {
        let path = diff.path.clone();
        let (before_content, existed) = snapshot_file(&path);
        record_backup(
            &mut self.applied_diff_history,
            AppliedDiffBackup {
                path,
                before_content,
                existed,
            },
        );
        meow_luna::tools::apply_pending_diff(&self.tool_executor, agent_id, diff)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use meow_luna::tools::ToolExecutor;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn temp_dir() -> PathBuf {
        // Unique per-test directory so parallel `cargo test --workspace`
        // invocations never collid on `remove_dir_all`/`create_dir_all` of the
        // same PID-based directory.
        static UNDO_TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "meow-engine-undo-test-{}-{}",
            std::process::id(),
            UNDO_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn undo_restores_original_bytes() {
        let dir = temp_dir();
        let file = dir.join("f.txt");
        fs::write(&file, "original\n").unwrap();

        let mut engine = LunaEngine::new();
        engine.tool_executor = ToolExecutor::with_root(dir.clone()).unwrap();
        engine.applied_diff_history.push(AppliedDiffBackup {
            path: file.clone(),
            before_content: "original\n".to_string(),
            existed: true,
        });
        fs::write(&file, "modified\n").unwrap();

        let result = engine.undo_last_edit().unwrap();
        assert_eq!(result, file);
        assert_eq!(fs::read_to_string(&file).unwrap(), "original\n");
    }

    #[test]
    fn undo_removes_newly_created_file() {
        let dir = temp_dir();
        let file = dir.join("new.txt");
        fs::write(&file, "new\n").unwrap();

        let mut engine = LunaEngine::new();
        engine.tool_executor = ToolExecutor::with_root(dir.clone()).unwrap();
        engine.applied_diff_history.push(AppliedDiffBackup {
            path: file.clone(),
            before_content: String::new(),
            existed: false,
        });

        let result = engine.undo_last_edit().unwrap();
        assert_eq!(result, file);
        assert!(!file.exists());
    }

    #[test]
    fn undo_history_caps_at_ten() {
        let dir = temp_dir();
        let mut history: Vec<AppliedDiffBackup> = Vec::new();
        for i in 0..11 {
            record_backup(
                &mut history,
                AppliedDiffBackup {
                    path: dir.join(format!("f{i}.txt")),
                    before_content: format!("content {i}"),
                    existed: true,
                },
            );
        }
        assert_eq!(history.len(), 10, "oldest entry must be evicted");
        assert!(
            !history.iter().any(|b| b.path.ends_with("f0.txt")),
            "oldest entry must be dropped"
        );
        assert!(history.iter().any(|b| b.path.ends_with("f10.txt")));
    }
}
