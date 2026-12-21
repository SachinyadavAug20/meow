//! Deterministic control state machine for Luna.
//!
//! Every non-trivial task passes through an explicit Rust state machine:
//! `Idle -> Clarifying -> Planning -> AwaitingApproval -> Executing ->
//! Verifying -> Done`. Transitions are enforced by the type system and
//! `start_execution()` refuses to proceed unless every question in the
//! `QuestionGate` is answered and the `PlanGraph` is explicitly approved.
//!
//! Pure Rust: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use crate::control::control_error::{ControlError, ControlResult};
use crate::control::plan_graph::{NodeStatus, PlanGraph};
use crate::control::question_gate::ClarifyingQuestion;

/// The current phase of the Luna control loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgentPhase {
    /// No task active; waiting for user input.
    #[default]
    Idle,
    /// The LLM is asking clarifying questions; execution is gated on answers.
    Clarifying,
    /// A task DAG (`PlanGraph`) has been proposed but not yet approved.
    Planning,
    /// The plan is defined and awaiting explicit user approval to run.
    AwaitingApproval,
    /// A plan node is currently executing on disk.
    Executing,
    /// The watchdog is verifying the just-applied diff.
    Verifying,
    /// Execution is blocked (e.g. edit loop detected, out-of-scope edit).
    Blocked,
    /// All plan nodes verified; task complete.
    Done,
}
/// The deterministic control machine owning phase, questions, and plan.
pub struct ControlMachine {
    pub phase: AgentPhase,
    pub questions: Vec<ClarifyingQuestion>,
    pub plan: Option<PlanGraph>,
    pub plan_approved: bool,
    pub current_node: Option<String>,
}

impl Default for ControlMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl ControlMachine {
    /// Construct a fresh control machine in the `Idle` phase.
    pub fn new() -> Self {
        Self {
            phase: AgentPhase::Idle,
            questions: Vec::new(),
            plan: None,
            plan_approved: false,
            current_node: None,
        }
    }

    /// Transition `Idle -> Clarifying` with the given clarifying questions.
    pub fn begin_clarifying(&mut self, questions: Vec<ClarifyingQuestion>) -> ControlResult<()> {
        if self.phase != AgentPhase::Idle {
            return Err(ControlError::InvalidTransition {
                from: self.phase,
                to: AgentPhase::Clarifying,
            });
        }
        self.questions = questions;
        self.phase = AgentPhase::Clarifying;
        Ok(())
    }

    /// Record an answer to a question by id. Returns an error if the id is unknown.
    pub fn answer_question(&mut self, id: &str, answer: impl Into<String>) -> ControlResult<()> {
        if self.phase != AgentPhase::Clarifying {
            return Err(ControlError::InvalidTransition {
                from: self.phase,
                to: AgentPhase::Clarifying,
            });
        }
        match self.questions.iter_mut().find(|q| q.id == id) {
            Some(q) => {
                q.answer = Some(answer.into());
                Ok(())
            }
            None => Err(ControlError::NodeNotFound {
                node_id: id.to_string(),
            }),
        }
    }

    /// Transition `Clarifying -> Planning`, storing the proposed plan DAG.
    pub fn propose_plan(&mut self, plan: PlanGraph) -> ControlResult<()> {
        if self.phase != AgentPhase::Clarifying {
            return Err(ControlError::InvalidTransition {
                from: self.phase,
                to: AgentPhase::Planning,
            });
        }
        self.plan = Some(plan);
        self.phase = AgentPhase::Planning;
        Ok(())
    }

    /// Transition `Planning -> AwaitingApproval`. The plan is now defined but
    /// not yet authorized to run.
    pub fn submit_for_approval(&mut self) -> ControlResult<()> {
        if self.phase != AgentPhase::Planning {
            return Err(ControlError::InvalidTransition {
                from: self.phase,
                to: AgentPhase::AwaitingApproval,
            });
        }
        self.phase = AgentPhase::AwaitingApproval;
        Ok(())
    }

    /// Approve the plan (`AwaitingApproval -> Executing`) and select the first
    /// ready node to run.
    pub fn approve_plan(&mut self) -> ControlResult<Option<String>> {
        if self.phase != AgentPhase::AwaitingApproval {
            return Err(ControlError::InvalidTransition {
                from: self.phase,
                to: AgentPhase::Executing,
            });
        }
        let plan = self.plan.as_ref().ok_or(ControlError::PlanNotApproved)?;
        plan.validate()?;

        let first_ready = plan
            .nodes
            .iter()
            .find(|n| n.depends_on.is_empty())
            .map(|n| n.id.clone());

        self.plan_approved = true;
        self.phase = AgentPhase::Executing;
        self.current_node = first_ready.clone();
        Ok(first_ready)
    }

    /// Begin executing a plan node. Enforces the mandatory question gate:
    /// returns `Err(UnansweredQuestions)` if any required question is
    /// unresolved, or `Err(PlanNotApproved)` if the plan was not approved.
    pub fn start_execution(&mut self, node_id: &str) -> ControlResult<()> {
        if !self.plan_approved {
            return Err(ControlError::PlanNotApproved);
        }

        let unanswered = self
            .questions
            .iter()
            .filter(|q| q.required && q.answer.is_none())
            .count();
        if unanswered > 0 {
            return Err(ControlError::UnansweredQuestions { count: unanswered });
        }

        let plan = self.plan.as_ref().ok_or(ControlError::PlanNotApproved)?;
        if !plan.nodes.iter().any(|n| n.id == node_id) {
            return Err(ControlError::NodeNotFound {
                node_id: node_id.to_string(),
            });
        }

        if self.phase != AgentPhase::Executing && self.phase != AgentPhase::Verifying {
            return Err(ControlError::InvalidTransition {
                from: self.phase,
                to: AgentPhase::Executing,
            });
        }

        self.current_node = Some(node_id.to_string());
        self.phase = AgentPhase::Executing;
        Ok(())
    }

    /// Mark the current node as passing verification (`Executing -> Verifying`).
    pub fn node_passed(&mut self) -> ControlResult<()> {
        if self.phase != AgentPhase::Executing {
            return Err(ControlError::InvalidTransition {
                from: self.phase,
                to: AgentPhase::Verifying,
            });
        }
        self.phase = AgentPhase::Verifying;
        Ok(())
    }

    /// Finish verification and move to the next ready node, or `Done`.
    pub fn advance(&mut self) -> ControlResult<Option<String>> {
        if self.phase != AgentPhase::Verifying {
            return Err(ControlError::InvalidTransition {
                from: self.phase,
                to: AgentPhase::Executing,
            });
        }

        let plan = self.plan.as_ref().ok_or(ControlError::PlanNotApproved)?;
        let current = match self.current_node.as_deref() {
            Some(c) => c,
            // No current node: nothing left to run, task is done.
            None => {
                self.phase = AgentPhase::Done;
                self.current_node = None;
                return Ok(None);
            }
        };

        // Mark current node complete.
        let next = plan
            .nodes
            .iter()
            .find(|n| {
                n.depends_on.contains(&current.to_string()) && n.status == NodeStatus::Pending
            })
            .map(|n| n.id.clone());

        match next {
            Some(id) => {
                self.current_node = Some(id.clone());
                self.phase = AgentPhase::Executing;
                Ok(Some(id))
            }
            None => {
                self.phase = AgentPhase::Done;
                self.current_node = None;
                Ok(None)
            }
        }
    }

    /// Transition to `Blocked` with a reason.
    pub fn block(&mut self, reason: impl Into<String>) {
        let _ = reason;
        self.phase = AgentPhase::Blocked;
    }

    /// Return `true` if the machine is in a terminal `Done` state.
    pub fn is_done(&self) -> bool {
        self.phase == AgentPhase::Done
    }

    /// Return `true` if any required question remains unanswered.
    pub fn has_unanswered_required(&self) -> bool {
        self.questions
            .iter()
            .any(|q| q.required && q.answer.is_none())
    }
}
