//! `ControlError` and `ControlResult` for the Luna control machine.
//!
//! Kept in a separate module so `state_machine.rs` stays under the LOC cap.

use crate::control::state_machine::AgentPhase;

/// Any failure raised by the control machine or watchdog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlError {
    /// `start_execution()` called while required questions are unanswered.
    UnansweredQuestions { count: usize },
    /// `start_execution()` called while the plan is not approved.
    PlanNotApproved,
    /// A phase transition is not permitted.
    InvalidTransition { from: AgentPhase, to: AgentPhase },
    /// Referenced plan node does not exist.
    NodeNotFound { node_id: String },
    /// The plan graph contains a cycle.
    CycleDetected { cycle: Vec<String> },
    /// A proposed edit targets a path outside the active node's `allowed_paths`.
    OutOfScope { path: String, node_id: String },
    /// A proposed edit would push a file over the LOC ceiling.
    LocCeilingExceeded {
        path: String,
        lines: usize,
        limit: usize,
    },
    /// Placeholder / slop detected in a proposed file body.
    SlopDetected { path: String, reason: String },
    /// Churn circuit breaker: repeated content hash or too many consecutive edits.
    EditLoopDetected { path: String },
    /// The node's deterministic verification command failed.
    CommandFailed {
        node_id: String,
        exit_code: Option<i32>,
        stderr: String,
    },
}

impl std::fmt::Display for ControlError {
    fn fmt(self: &ControlError, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ControlError::UnansweredQuestions { count } => {
                write!(f, "{count} clarifying question(s) unanswered")
            }
            ControlError::PlanNotApproved => write!(f, "plan not approved by user"),
            ControlError::InvalidTransition { from, to } => {
                write!(f, "invalid transition {from:?} -> {to:?}")
            }
            ControlError::NodeNotFound { node_id } => {
                write!(f, "plan node `{node_id}` not found")
            }
            ControlError::CycleDetected { cycle } => {
                write!(f, "plan graph cycle: {:?}", cycle.join(" -> "))
            }
            ControlError::OutOfScope { path, node_id } => {
                write!(f, "path `{path}` out of scope for node `{node_id}`")
            }
            ControlError::LocCeilingExceeded { path, lines, limit } => {
                write!(f, "`{path}` is {lines} lines, exceeds limit {limit}")
            }
            ControlError::SlopDetected { path, reason } => {
                write!(f, "slop in `{path}`: {reason}")
            }
            ControlError::EditLoopDetected { path } => {
                write!(f, "edit loop detected on `{path}`")
            }
            ControlError::CommandFailed {
                node_id,
                exit_code,
                stderr,
            } => {
                write!(
                    f,
                    "verification command for `{node_id}` failed (exit {:?}): {stderr}",
                    exit_code
                )
            }
        }
    }
}

impl std::error::Error for ControlError {}

/// Result type for control-machine operations.
pub type ControlResult<T> = Result<T, ControlError>;
