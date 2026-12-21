//! Arbitration and lock acquisition for the multi-agent coordinator.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;

use crate::agents::locks::{AgentId, LockError};
use crate::agents::scope::AgentRole;
use crate::control::plan_graph::PlanGraph;
use crate::control::watchdog::Watchdog;

/// Result of a coordinator arbitration request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArbitrateVerdict {
    /// The edit is permitted: the worker holds the write lease and the watchdog
    /// accepted it.
    Accept,
    /// The edit is denied: another agent holds the lock or the path is out of
    /// domain for this worker's role.
    Denied(LockDeniedReason),
}

/// Why an edit was denied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockDeniedReason {
    /// Another agent holds an exclusive write lease on the file.
    LockedByOther { holder: AgentId, path: String },
    /// The path is outside this worker's domain scope.
    OutOfDomain { role: AgentRole, path: String },
    /// The watchdog rejected the edit (scope / LOC / slop / churn).
    WatchdogRejected { path: String, error: String },
    /// The worker's loop breaker has paused it.
    WorkerPaused { worker_id: AgentId },
}

/// Content hash for loop detection.
fn hash_content(content: &str) -> u64 {
    let mut h = DefaultHasher::new();
    content.hash(&mut h);
    h.finish()
}

impl super::MultiAgentCoordinator {
    /// Deterministically arbitrate a proposed file edit by `worker_id`.
    /// Returns `ArbitrateVerdict::Accept` only if the worker holds the write
    /// lease, the path is in-domain, and the watchdog accepts the edit.
    pub fn arbitrate(
        &mut self,
        worker_id: AgentId,
        graph: &PlanGraph,
        watchdog: &mut Watchdog,
        path: &str,
        content: &str,
    ) -> ArbitrateVerdict {
        let state = match self.workers.get(&worker_id) {
            Some(s) => s,
            None => return ArbitrateVerdict::Denied(LockDeniedReason::WorkerPaused { worker_id }),
        };
        if state.status != super::WorkerStatus::Running {
            return ArbitrateVerdict::Denied(LockDeniedReason::WorkerPaused { worker_id });
        }

        // 1. Domain check: path must be in this worker's allowed scope.
        if !state
            .allowed_paths
            .iter()
            .any(|p| path.starts_with(p.as_str()))
        {
            return ArbitrateVerdict::Denied(LockDeniedReason::OutOfDomain {
                role: state.role,
                path: path.to_string(),
            });
        }

        // 2. Lock check: worker must hold the write lease.
        let table = self.lock_table.lock().unwrap();
        let holder = table.write_holder(Path::new(path));
        drop(table);
        match holder {
            Some(h) if h == worker_id => {}
            Some(h) => {
                return ArbitrateVerdict::Denied(LockDeniedReason::LockedByOther {
                    holder: h,
                    path: path.to_string(),
                });
            }
            None => {
                return ArbitrateVerdict::Denied(LockDeniedReason::LockedByOther {
                    holder: worker_id,
                    path: path.to_string(),
                });
            }
        }

        // 3. Watchdog check.
        let verdict = watchdog.check_edit(&state.node_id, graph, path, content);
        match verdict {
            crate::control::watchdog::WatchdogVerdict::Accept => {
                let state = self.workers.get_mut(&worker_id).unwrap();
                state.consecutive_failures = 0;
                state.last_edit_hash = Some(hash_content(content));
                ArbitrateVerdict::Accept
            }
            crate::control::watchdog::WatchdogVerdict::Reject(e) => {
                let state = self.workers.get_mut(&worker_id).unwrap();
                state.consecutive_failures += 1;
                if state.consecutive_failures >= 3 {
                    state.status = super::WorkerStatus::Paused;
                    return ArbitrateVerdict::Denied(LockDeniedReason::WorkerPaused { worker_id });
                }
                ArbitrateVerdict::Denied(LockDeniedReason::WatchdogRejected {
                    path: path.to_string(),
                    error: e.to_string(),
                })
            }
        }
    }

    /// Acquire a write lease for `worker_id` on `path` (called by a worker
    /// before editing). Returns the `LeaseGuard` on success.
    pub fn acquire_worker_lock(
        &self,
        worker_id: AgentId,
        path: &str,
    ) -> Result<crate::agents::locks::LeaseGuard, LockError> {
        let state = self.workers.get(&worker_id).ok_or(LockError::NotHeld {
            path: path.to_string(),
        })?;
        if !state
            .allowed_paths
            .iter()
            .any(|p| path.starts_with(p.as_str()))
        {
            return Err(LockError::WriteConflict {
                holder_agent_id: worker_id,
                path: path.to_string(),
            });
        }
        let mut table = self.lock_table.lock().unwrap();
        table.acquire_write(worker_id, Path::new(path), None)?;
        Ok(crate::agents::locks::LeaseGuard::new(
            self.lock_table.clone(),
            worker_id,
            path.into(),
            true,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::coordinator::MultiAgentCoordinator;
    use crate::agents::scope::DomainPolicy;
    use crate::control::plan_graph::{PlanGraph, PlanNode};

    fn graph_with_nodes() -> PlanGraph {
        let mut g = PlanGraph::new("test");
        g.add_node(PlanNode::new(
            "a",
            "A",
            vec!["crates/meow-ui/src/a.rs".into()],
            vec![],
        ));
        g.add_node(PlanNode::new(
            "b",
            "B",
            vec!["crates/meow-lsp/src/b.rs".into()],
            vec![],
        ));
        g.add_node(PlanNode::new(
            "c",
            "C",
            vec!["crates/meow-core/src/c.rs".into()],
            vec![],
        ));
        g
    }

    #[test]
    fn seed_and_assign_parallel_disjoint() {
        let mut coord = MultiAgentCoordinator::new();
        let g = graph_with_nodes();
        coord.seed_from_plan(&g).unwrap();
        let w1 = coord.assign_next(&g).unwrap();
        let w2 = coord.assign_next(&g).unwrap();
        assert_ne!(w1, w2);
        assert_eq!(coord.running_count(), 2);
        // All three nodes are disjoint, but cap is 2, so a third cannot start yet.
        assert!(coord.assign_next(&g).is_none()); // cap reached: 2 running
        // Complete one worker, which internally starts the third.
        coord.complete_worker(w1, &g).unwrap();
        assert_eq!(coord.running_count(), 2);
    }

    #[test]
    fn concurrency_cap_respected() {
        let mut coord = MultiAgentCoordinator::new_with(DomainPolicy::new(), 1);
        let mut g = PlanGraph::new("cap");
        g.add_node(PlanNode::new("a", "A", vec!["src/a.rs".into()], vec![]));
        g.add_node(PlanNode::new("b", "B", vec!["src/b.rs".into()], vec![]));
        coord.seed_from_plan(&g).unwrap();
        assert!(coord.assign_next(&g).is_some());
        assert!(coord.assign_next(&g).is_none()); // cap = 1
    }

    #[test]
    fn arbitrate_accepts_in_domain_lock_holder() {
        let mut coord = MultiAgentCoordinator::new();
        let mut g = PlanGraph::new("g");
        g.add_node(PlanNode::new(
            "a",
            "A",
            vec!["crates/meow-ui/src/a.rs".into()],
            vec![],
        ));
        coord.seed_from_plan(&g).unwrap();
        let worker = coord.assign_next(&g).unwrap();
        // Acquire the lock first, then arbitrate should accept.
        let _guard = coord
            .acquire_worker_lock(worker, "crates/meow-ui/src/a.rs")
            .unwrap();
        let mut watchdog = Watchdog::new();
        let verdict = coord.arbitrate(
            worker,
            &g,
            &mut watchdog,
            "crates/meow-ui/src/a.rs",
            "pub fn main() {}\n",
        );
        assert!(matches!(verdict, ArbitrateVerdict::Accept));
    }

    #[test]
    fn arbitrate_denies_out_of_domain() {
        let mut coord = MultiAgentCoordinator::new();
        let mut g = PlanGraph::new("g");
        g.add_node(PlanNode::new(
            "a",
            "A",
            vec!["crates/meow-ui/src/a.rs".into()],
            vec![],
        ));
        coord.seed_from_plan(&g).unwrap();
        let worker = coord.assign_next(&g).unwrap();
        let mut watchdog = Watchdog::new();
        let verdict = coord.arbitrate(worker, &g, &mut watchdog, "crates/meow-lsp/src/b.rs", "x\n");
        assert!(matches!(
            verdict,
            ArbitrateVerdict::Denied(LockDeniedReason::OutOfDomain { .. })
        ));
    }
}
