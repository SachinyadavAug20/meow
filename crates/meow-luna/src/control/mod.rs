//! Deterministic control core for Luna: state machine, question gate, plan
//! DAG, and anti-slop watchdog.

pub mod control_error;
pub mod plan_graph;
pub mod question_gate;
pub mod state_machine;
pub mod watchdog;
pub mod watchdog_checks;

pub use control_error::{ControlError, ControlResult};
pub use plan_graph::{NodeStatus, PlanGraph, PlanNode};
pub use question_gate::{ClarifyingQuestion, parse_clarifying_questions};
pub use state_machine::{AgentPhase, ControlMachine};
pub use watchdog::{Watchdog, WatchdogVerdict};
pub use watchdog_checks::EditTrace;
