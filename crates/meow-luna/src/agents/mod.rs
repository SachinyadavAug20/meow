//! Deterministic multi-agent orchestration for Luna.
//!
//! Domain-specialized workers (`Ui`, `Backend`, `Lsp`, `Infra`, `Tests`)
//! share a `FileLockTable` and a `DomainPolicy`. A `MultiAgentCoordinator`
//! schedules independent non-overlapping plan nodes into parallel lanes,
//! arbitrates every proposed file edit through shared resource arbitration,
//! and pauses workers that fall into `sed` loops via a per-agent loop breaker.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

pub mod coordinator;
pub mod coordinator_arb;
pub mod glob_matching;
pub mod locks;
pub mod scope;

pub use coordinator::{MultiAgentCoordinator, WorkerEvent, WorkerState, WorkerStatus};
pub use coordinator_arb::{ArbitrateVerdict, LockDeniedReason};
pub use locks::{AgentId, FileLockTable, LeaseGuard, LockEntry, LockError, LockResult};
pub use scope::{AgentRole, DomainPolicy, OverlapConflict};
