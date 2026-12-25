//! Controlled-mode flow methods for [`LunaEngine`].
//!
//! These methods wire the UI to the deterministic control machine
//! (`ControlMachine` → `PlanGraph` → `MultiAgentCoordinator`) and the scoped
//! tool executor. Zero no-op closures: every button maps to a live method.

use crate::luna::engine_undo::{AppliedDiffBackup, record_backup, snapshot_file};
use meow_luna::control::plan_graph::PlanNode;
use meow_luna::control::{AgentPhase, ClarifyingQuestion, ControlError, ControlResult, PlanGraph};
use meow_luna::tools::{ExecutorResult, PendingDiff, VerificationOutcome};
use std::path::PathBuf;

impl crate::luna::engine::LunaEngine {
    /// Set the execution mode.
    pub fn set_mode(&mut self, mode: super::LunaMode) {
        self.luna_mode = mode;
    }

    /// Transition `Idle -> Clarifying` with the given clarifying questions.
    /// Only valid in `Controlled` mode.
    pub fn begin_clarifying(&mut self, questions: Vec<ClarifyingQuestion>) -> ControlResult<()> {
        if self.luna_mode != super::LunaMode::Controlled {
            return Err(ControlError::InvalidTransition {
                from: self.control.phase,
                to: AgentPhase::Clarifying,
            });
        }
        self.control.begin_clarifying(questions)
    }

    /// Record an answer to a clarifying question by id.
    pub fn answer_question(&mut self, id: &str, answer: impl Into<String>) -> ControlResult<()> {
        self.control.answer_question(id, answer)
    }

    /// Transition `Clarifying -> Planning`, storing the proposed plan DAG.
    pub fn propose_plan(&mut self, plan: PlanGraph) -> ControlResult<()> {
        self.control.propose_plan(plan)
    }

    /// Transition `Planning -> AwaitingApproval`.
    pub fn submit_for_approval(&mut self) -> ControlResult<()> {
        self.control.submit_for_approval()
    }

    /// Approve the plan (`AwaitingApproval -> Executing`) and select the first
    /// ready node to run.
    pub fn approve_plan(&mut self) -> ControlResult<Option<String>> {
        self.control.approve_plan()
    }

    /// Begin executing a plan node. Enforces the question gate and approval.
    pub fn start_execution(&mut self, node_id: &str) -> ControlResult<()> {
        self.control.start_execution(node_id)
    }

    /// Mark the current node as passing verification (`Executing -> Verifying`).
    pub fn node_passed(&mut self) -> ControlResult<()> {
        self.control.node_passed()
    }

    /// Finish verification and advance to the next node, or `Done`.
    pub fn advance(&mut self) -> ControlResult<Option<String>> {
        self.control.advance()
    }

    /// Return `true` if any required question remains unanswered.
    pub fn has_unanswered_required(&self) -> bool {
        self.control.has_unanswered_required()
    }

    /// Propose a file edit through the scoped tool executor + watchdog.
    /// Produces a `PendingDiff` for user approval; does not write to disk.
    pub fn propose_file_edit(
        &mut self,
        agent_id: u64,
        node: &PlanNode,
        path: PathBuf,
        new_content: String,
    ) -> ExecutorResult<PendingDiff> {
        meow_luna::tools::propose_file_edit(
            &self.tool_executor,
            agent_id,
            node,
            meow_luna::tools::ProposeFileEditArgs {
                path,
                new_content,
                old_str: None,
                new_str: None,
                node_id: Some(node.id.clone()),
            },
        )
    }

    /// Apply an approved `PendingDiff` to disk atomically (temp + rename).
    /// Records an undo backup first so `Undo Last Edit` can restore the
    /// pre-edit bytes.
    pub fn apply_pending_diff(&mut self, agent_id: u64, diff: &PendingDiff) -> ExecutorResult<()> {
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

    /// Run a verification command on a background thread with timeout.
    pub fn run_verification(&self, cmd: String) -> ExecutorResult<VerificationOutcome> {
        meow_luna::tools::run_verification(
            &self.tool_executor,
            cmd,
            None,
            self.loop_cancel.clone().unwrap_or_default(),
        )
    }
}
