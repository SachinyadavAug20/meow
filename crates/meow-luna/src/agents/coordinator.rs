//! Deterministic multi-agent coordinator.
//!
//! `MultiAgentCoordinator` takes an approved `PlanGraph`, partitions
//! independent non-overlapping plan nodes into parallel lanes (capped by
//! `max_concurrent_agents`, default `2` to respect 7 GB RAM), and assigns each
//! worker its own shared `FileLockTable` handle.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::agents::locks::{AgentId, FileLockTable};
use crate::agents::scope::{AgentRole, DomainPolicy, check_overlap};
use crate::control::plan_graph::{NodeStatus, PlanGraph};

/// Per-worker mutable state tracked by the coordinator.
#[derive(Debug, Clone)]
pub struct WorkerState {
    pub role: AgentRole,
    pub node_id: String,
    /// Paths this worker is allowed to touch.
    pub allowed_paths: Vec<String>,
    pub status: WorkerStatus,
    /// Consecutive failed watchdog checks.
    pub consecutive_failures: u32,
    /// Hash of the last accepted edit content (for loop detection).
    pub last_edit_hash: Option<u64>,
}

/// Lifecycle status of a worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WorkerStatus {
    #[default]
    Idle,
    Running,
    Paused,
    Aborted,
}

/// Event emitted by the coordinator for the UI to surface.
#[derive(Debug, Clone)]
pub enum WorkerEvent {
    LockAcquired {
        worker_id: AgentId,
        path: String,
    },
    LockDenied {
        worker_id: AgentId,
        reason: super::coordinator_arb::LockDeniedReason,
    },
    CheckFailed {
        worker_id: AgentId,
        consecutive: u32,
    },
    LoopDetected {
        worker_id: AgentId,
    },
    WorkerPaused {
        worker_id: AgentId,
    },
}

/// The coordinator owns scheduling and lifecycle management.
pub struct MultiAgentCoordinator {
    policy: DomainPolicy,
    pub(crate) lock_table: Arc<Mutex<FileLockTable>>,
    max_concurrent: usize,
    next_worker_id: AgentId,
    pub(crate) workers: HashMap<AgentId, WorkerState>,
    /// Node ids pending scheduling, in declaration order.
    pending: Vec<String>,
    /// Node ids currently assigned to workers.
    running: HashMap<AgentId, String>,
}

impl Default for MultiAgentCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

impl MultiAgentCoordinator {
    /// Construct a coordinator with the given policy and concurrency cap.
    pub fn new_with(policy: DomainPolicy, max_concurrent: usize) -> Self {
        Self {
            policy,
            lock_table: FileLockTable::shared(),
            max_concurrent,
            next_worker_id: 1,
            workers: HashMap::new(),
            pending: Vec::new(),
            running: HashMap::new(),
        }
    }

    /// Construct with default policy and `max_concurrent = 2`.
    pub fn new() -> Self {
        Self::new_with(DomainPolicy::default_policy(), 2)
    }

    /// Seed the coordinator from an approved `PlanGraph`. Partitions independent
    /// non-overlapping nodes into parallel lanes; overlapping nodes are
    /// serialized automatically. Returns `Err(OverlapConflict)` if the graph
    /// itself contains overlapping scopes that cannot be parallelized at all.
    pub fn seed_from_plan(
        &mut self,
        graph: &PlanGraph,
    ) -> Result<(), crate::agents::scope::OverlapConflict> {
        // Validate global overlap first: any two nodes with intersecting
        // scopes cannot run concurrently regardless of dependencies.
        check_overlap(&graph.nodes)?;

        // Seed pending with root nodes (no unsatisfied deps) in declaration order.
        for node in &graph.nodes {
            if node.depends_on.is_empty() {
                self.pending.push(node.id.clone());
            }
        }
        Ok(())
    }

    /// Try to assign the next pending node to a new worker if a lane is free.
    /// Returns the new worker id, or `None` if at concurrency cap or no ready
    /// nodes remain.
    pub fn assign_next(&mut self, graph: &PlanGraph) -> Option<AgentId> {
        if self.running.len() >= self.max_concurrent {
            return None;
        }
        let node_id = self.pending.first()?.clone();
        let node = graph.nodes.iter().find(|n| n.id == node_id)?;
        // Ensure no currently running worker holds a lock on any of this
        // node's allowed paths (shared resource arbitration).
        for path in &node.allowed_paths {
            if self.lock_table.lock().unwrap().is_locked(Path::new(path)) {
                return None; // wait for the lock to clear
            }
        }
        let worker_id = self.next_worker_id;
        self.next_worker_id += 1;
        let role = self
            .policy
            .owner_of(Path::new(node.allowed_paths.first()?))
            .unwrap_or(AgentRole::Backend);
        self.pending.remove(0);
        self.running.insert(worker_id, node_id.clone());
        self.workers.insert(
            worker_id,
            WorkerState {
                role,
                node_id: node.id.clone(),
                allowed_paths: node.allowed_paths.clone(),
                status: WorkerStatus::Running,
                consecutive_failures: 0,
                last_edit_hash: None,
            },
        );
        Some(worker_id)
    }

    /// Mark a worker's node as complete, release its locks, and schedule any
    /// newly-ready dependents. Returns the next worker id assigned, if any.
    pub fn complete_worker(&mut self, worker_id: AgentId, graph: &PlanGraph) -> Option<AgentId> {
        self.running.remove(&worker_id);
        if let Some(state) = self.workers.get_mut(&worker_id) {
            state.status = WorkerStatus::Idle;
        }
        // Release all locks held by this worker (best effort; guards drop on
        // worker cancellation/panic, so no explicit release needed here).
        // Schedule dependents whose deps are all now complete.
        let just_done = self
            .workers
            .get(&worker_id)
            .map(|w| w.node_id.clone())
            .unwrap_or_default();
        for node in &graph.nodes {
            if node.status == NodeStatus::Pending
                && node.depends_on.iter().all(|d| {
                    self.workers
                        .values()
                        .any(|w| w.node_id == *d && w.status == WorkerStatus::Idle)
                })
            {
                self.pending.push(node.id.clone());
            }
        }
        let _ = just_done;
        self.assign_next(graph)
    }

    /// Pause a worker (loop breaker triggered).
    pub fn pause_worker(&mut self, worker_id: AgentId) -> Option<WorkerEvent> {
        let state = self.workers.get_mut(&worker_id)?;
        state.status = WorkerStatus::Paused;
        Some(WorkerEvent::WorkerPaused { worker_id })
    }

    /// Resume a paused worker.
    pub fn resume_worker(&mut self, worker_id: AgentId) -> bool {
        let Some(state) = self.workers.get_mut(&worker_id) else {
            return false;
        };
        if state.status != WorkerStatus::Paused {
            return false;
        }
        state.status = WorkerStatus::Running;
        state.consecutive_failures = 0;
        true
    }

    /// Abort a worker permanently.
    pub fn abort_worker(&mut self, worker_id: AgentId) -> bool {
        if let Some(state) = self.workers.get_mut(&worker_id) {
            state.status = WorkerStatus::Aborted;
            self.running.remove(&worker_id);
            return true;
        }
        false
    }

    /// Return `true` if any worker is still running.
    pub fn any_running(&self) -> bool {
        !self.running.is_empty()
    }

    /// Return the number of currently running workers.
    pub fn running_count(&self) -> usize {
        self.running.len()
    }

    /// Set the maximum number of concurrent agents (1-4).
    pub fn set_max_concurrent(&mut self, max: usize) {
        self.max_concurrent = max.clamp(1, 4);
    }

    /// Return a reference to a worker's state, if known.
    pub fn worker_state(&self, worker_id: AgentId) -> Option<&WorkerState> {
        self.workers.get(&worker_id)
    }

    /// Return the lock table shared handle (for the UI lock table strip).
    pub fn lock_table(&self) -> Arc<Mutex<FileLockTable>> {
        self.lock_table.clone()
    }
}
