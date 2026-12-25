//! File-edit operations: `propose_file_edit` and `apply_pending_diff`.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::agents::locks::LockError;
use crate::control::plan_graph::{PlanGraph, PlanNode};
use crate::control::watchdog::WatchdogVerdict;
use crate::tools::types::{
    ExecutorError, ExecutorResult, PendingDiff, ProposeFileEditArgs, ToolExecutor,
};

/// Monotonically increasing counter for unique temp-file names.
static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// RAII guard for an exclusive write lease. Releases the lease on drop so
/// early `?` returns can never leak the lock.
struct WriteLease {
    locks: std::sync::Arc<std::sync::Mutex<crate::agents::locks::FileLockTable>>,
    agent_id: u64,
    path: std::path::PathBuf,
}

impl Drop for WriteLease {
    fn drop(&mut self) {
        if let Ok(mut table) = self.locks.lock() {
            let _ = table.release(self.agent_id, &self.path);
        }
    }
}

/// Propose a file edit: canonicalize & guard the path, acquire an exclusive
/// write lease, run the watchdog checks (scope, LOC, slop, churn), and produce
/// a `PendingDiff` for user approval.
///
/// The file is NOT written to disk here — the caller (UI) must approve the
/// `PendingDiff` first, then call [`apply_pending_diff`].
///
/// Search-and-replace mode: when `args.old_str` and `args.new_str` are both
/// `Some`, the edit replaces the exact single occurrence of `old_str` in the
/// current file content with `new_str` (zero or >1 matches is rejected) so the
/// model can edit large files without rewriting them wholesale.
pub fn propose_file_edit(
    executor: &ToolExecutor,
    agent_id: u64,
    node: &PlanNode,
    args: ProposeFileEditArgs,
) -> ExecutorResult<PendingDiff> {
    let canonical = executor.root.canonicalize_and_guard(&args.path)?;

    // Scope guard: path must be within the node's allowed_paths.
    let relative = executor.root.relativize(&canonical);
    if !node.is_path_allowed(relative.to_str().unwrap_or("")) {
        return Err(ExecutorError::WatchdogRejected {
            path: canonical.to_string_lossy().to_string(),
            verdict: "path out of scope for node".to_string(),
        });
    }

    // Acquire exclusive write lease (RAII: released on every early return).
    let _lease = acquire_write_lease(executor, agent_id, &canonical)?;

    // Read old content (empty for a brand-new file).
    let old_content = if canonical.exists() {
        std::fs::read_to_string(&canonical).map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?
    } else {
        String::new()
    };

    // Resolve the proposed new content, supporting search-and-replace mode.
    let new_content = resolve_new_content(&old_content, &args)?;

    // Watchdog checks.
    let mut watchdog = executor.watchdog.lock().map_err(|e| ExecutorError::Io {
        path: canonical.to_string_lossy().to_string(),
        reason: e.to_string(),
    })?;
    let mut graph = PlanGraph::new("tool edit");
    graph.add_node(node.clone());
    let verdict = watchdog.check_edit(
        node.id.as_str(),
        &graph,
        canonical.to_str().unwrap_or(""),
        &new_content,
    );
    match verdict {
        WatchdogVerdict::Accept => {}
        WatchdogVerdict::Reject(err) => {
            return Err(ExecutorError::WatchdogRejected {
                path: canonical.to_string_lossy().to_string(),
                verdict: err.to_string(),
            });
        }
    }

    // Build unified diff.
    let diff = crate::tools::diff::unified_diff(&canonical, &old_content, &new_content);

    Ok(PendingDiff {
        path: canonical,
        old_content,
        new_content,
        diff,
        node_id: args.node_id.clone(),
    })
}

/// Resolve the proposed new content, honoring search-and-replace mode when
/// `old_str`/`new_str` are provided. Falls back to full-file `new_content`.
fn resolve_new_content(old_content: &str, args: &ProposeFileEditArgs) -> ExecutorResult<String> {
    match (&args.old_str, &args.new_str) {
        (Some(old_str), Some(new_str)) => {
            let matches = match_count(old_content, old_str);
            match matches {
                0 => Err(ExecutorError::EditConflict {
                    path: args.path.to_string_lossy().to_string(),
                    reason: format!("search string not found in file: {old_str:?}"),
                }),
                1 => Ok(old_content.replace(old_str, new_str)),
                n => Err(ExecutorError::EditConflict {
                    path: args.path.to_string_lossy().to_string(),
                    reason: format!(
                        "search string matched {n} times in file; search-and-replace requires exactly one match: {old_str:?}"
                    ),
                }),
            }
        }
        (None, None) | (None, Some(_)) | (Some(_), None) => {
            // Full-file replacement (new_content is authoritative).
            Ok(args.new_content.clone())
        }
    }
}

/// Count non-overlapping occurrences of `needle` in `haystack`.
fn match_count(haystack: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    haystack.match_indices(needle).count()
}

/// Acquire an exclusive write lease for `path` (RAII guard).
fn acquire_write_lease(
    executor: &ToolExecutor,
    agent_id: u64,
    canonical: &std::path::Path,
) -> ExecutorResult<WriteLease> {
    let mut table = executor.locks.lock().map_err(|e| ExecutorError::Io {
        path: canonical.to_string_lossy().to_string(),
        reason: e.to_string(),
    })?;
    table
        .acquire_write(agent_id, canonical, None)
        .map_err(|e| match e {
            LockError::WriteConflict {
                holder_agent_id, ..
            } => ExecutorError::LockConflict {
                path: canonical.to_string_lossy().to_string(),
                reason: format!("write lock held by agent {holder_agent_id}"),
            },
            _ => ExecutorError::Io {
                path: canonical.to_string_lossy().to_string(),
                reason: e.to_string(),
            },
        })?;
    Ok(WriteLease {
        locks: executor.locks.clone(),
        agent_id,
        path: canonical.to_path_buf(),
    })
}

/// Apply an approved `PendingDiff` to disk atomically (write temp + rename).
/// Re-acquires the write lease for the duration of the write.
///
/// Before writing, re-reads the file under the write lock and rejects the edit
/// with an `EditConflict` if the on-disk content no longer matches
/// `diff.old_content` (dirty-file conflict), unless this is a brand-new file.
pub fn apply_pending_diff(
    executor: &ToolExecutor,
    agent_id: u64,
    diff: &PendingDiff,
) -> ExecutorResult<()> {
    let canonical = &diff.path;

    // Acquire exclusive write lease (RAII).
    let _lease = acquire_write_lease(executor, agent_id, canonical)?;

    // Dirty-file conflict check: re-read the file under the write lock.
    if canonical.exists() {
        let current = std::fs::read_to_string(canonical).map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        if current != diff.old_content {
            return Err(ExecutorError::EditConflict {
                path: canonical.to_string_lossy().to_string(),
                reason: "file on disk changed since the diff was proposed; re-read and re-propose"
                    .to_string(),
            });
        }
    }

    // Create parent directory for brand-new files (e.g. src/new_mod/foo.rs).
    if let Some(parent) = canonical.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
    }

    // Atomic write: unique temp file in the same directory, then rename.
    let temp = unique_temp_path(canonical);
    let write_result =
        std::fs::write(&temp, &diff.new_content).and_then(|()| std::fs::rename(&temp, canonical));
    if let Err(e) = write_result {
        // Best-effort cleanup of the orphaned temp file.
        let _ = std::fs::remove_file(&temp);
        return Err(ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        });
    }

    Ok(())
}

/// Build a unique temp-file path in the same directory as `canonical`
/// (PID + monotonic counter) so concurrent edits never collide.
fn unique_temp_path(canonical: &std::path::Path) -> std::path::PathBuf {
    let pid = std::process::id();
    let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = canonical
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file");
    let parent = canonical.parent().unwrap_or(std::path::Path::new("."));
    parent.join(format!(".{name}.meow-tmp.{pid}.{n}"))
}
