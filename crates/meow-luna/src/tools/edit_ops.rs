//! File-edit operations: `propose_file_edit` and `apply_pending_diff`.

use crate::agents::locks::LockError;
use crate::control::plan_graph::{PlanGraph, PlanNode};
use crate::control::watchdog::WatchdogVerdict;
use crate::tools::types::{
    ExecutorError, ExecutorResult, PendingDiff, ProposeFileEditArgs, ToolExecutor,
};

/// Propose a file edit: canonicalize & guard the path, acquire an exclusive
/// write lease, run the watchdog checks (scope, LOC, slop, churn), and produce
/// a `PendingDiff` for user approval.
///
/// The file is NOT written to disk here — the caller (UI) must approve the
/// `PendingDiff` first, then call [`apply_pending_diff`].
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

    // Acquire exclusive write lease.
    {
        let mut table = executor.locks.lock().map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        table
            .acquire_write(agent_id, &canonical, None)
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
    }

    // Read old content.
    let old_content = if canonical.exists() {
        std::fs::read_to_string(&canonical).map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?
    } else {
        String::new()
    };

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
        &args.new_content,
    );
    match verdict {
        WatchdogVerdict::Accept => {}
        WatchdogVerdict::Reject(err) => {
            // Release write lease before returning.
            {
                let mut table = executor.locks.lock().map_err(|e2| ExecutorError::Io {
                    path: canonical.to_string_lossy().to_string(),
                    reason: e2.to_string(),
                })?;
                let _ = table.release(agent_id, &canonical);
            }
            return Err(ExecutorError::WatchdogRejected {
                path: canonical.to_string_lossy().to_string(),
                verdict: err.to_string(),
            });
        }
    }

    // Build unified diff.
    let diff = crate::tools::diff::unified_diff(&canonical, &old_content, &args.new_content);

    // Release write lease (edit not yet applied — only the diff is produced).
    {
        let mut table = executor.locks.lock().map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        let _ = table.release(agent_id, &canonical);
    }

    Ok(PendingDiff {
        path: canonical,
        old_content,
        new_content: args.new_content,
        diff,
        node_id: args.node_id.clone(),
    })
}

/// Apply an approved `PendingDiff` to disk atomically (write temp + rename).
/// Re-acquires the write lease for the duration of the write.
pub fn apply_pending_diff(
    executor: &ToolExecutor,
    agent_id: u64,
    diff: &PendingDiff,
) -> ExecutorResult<()> {
    let canonical = &diff.path;

    // Acquire exclusive write lease.
    {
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
    }

    // Atomic write: write to temp file in same dir, then rename.
    let temp = canonical.with_extension("meow-tmp");
    std::fs::write(&temp, &diff.new_content).map_err(|e| ExecutorError::Io {
        path: canonical.to_string_lossy().to_string(),
        reason: e.to_string(),
    })?;
    std::fs::rename(&temp, canonical).map_err(|e| ExecutorError::Io {
        path: canonical.to_string_lossy().to_string(),
        reason: e.to_string(),
    })?;

    // Release write lease.
    {
        let mut table = executor.locks.lock().map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        let _ = table.release(agent_id, canonical);
    }

    Ok(())
}
