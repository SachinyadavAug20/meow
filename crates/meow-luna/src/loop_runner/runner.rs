//! `AgentLoopRunner` public types: events, handle, and the runner handle.
//!
//! The [`RunnerInner`] implementation lives in [`crate::loop_runner::runner_inner`]
//! and tool dispatch in [`crate::loop_runner::runner_tools`].

use crate::event::WakeCallback;
use crate::provider::LlmProvider;
use crate::tools::{ExecutorResult, PendingDiff, ToolExecutor};
use crate::types::CancelToken;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

/// Event emitted by the runner, delivered to the consumer's `on_event`
/// callback. The UI is woken after each event via `wake`.
#[derive(Debug, Clone)]
pub enum LoopEvent {
    /// Incremental text delta from the LLM.
    Delta { text: String },
    /// Incremental reasoning/thinking delta (never sent back in follow-up prompts).
    ThinkingDelta { text: String },
    /// A tool call emitted by the LLM.
    ToolCall { name: String, arguments: String },
    /// Result of a tool execution fed back to the conversation.
    ToolResult { tool: String, result: String },
    /// A `propose_file_edit` diff awaiting user approval. The runner blocks
    /// here until [`LoopHandle::respond`] is called.
    DiffProposed(PendingDiff),
    /// An approved diff was applied to disk; the matching open buffer should
    /// be reloaded.
    FileModified(PathBuf),
    /// Stream completed normally (no more tool calls).
    Done,
    /// Stream terminated with an error.
    Error(String),
    /// Final token usage for the completed request.
    Usage { usage: crate::types::TokenUsage },
}

/// The UI's response to a [`LoopEvent::DiffProposed`].
#[derive(Debug, Clone)]
pub enum DiffResponse {
    Accept,
    Reject(String),
}

/// Outcome of the loop run.
#[derive(Debug, Clone)]
pub struct LoopResult {
    pub turns_used: usize,
    pub cancelled: bool,
    pub final_text: String,
}

/// Handle returned by [`AgentLoopRunner::spawn`]. Lets the UI receive proposed
/// diffs and send accept/reject responses back to the background thread.
pub struct LoopHandle {
    diff_rx: mpsc::Receiver<PendingDiff>,
    response_tx: mpsc::Sender<DiffResponse>,
    handle: Option<thread::JoinHandle<LoopResult>>,
}

impl LoopHandle {
    /// Non-blocking: take the next proposed diff, if any.
    pub fn next_diff(&self) -> Option<PendingDiff> {
        self.diff_rx.try_recv().ok()
    }

    /// Send an accept/reject response to the blocked runner thread.
    pub fn respond(&self, resp: DiffResponse) {
        let _ = self.response_tx.send(resp);
    }

    /// Join the background thread and return the final result.
    pub fn join(mut self) -> LoopResult {
        self.handle
            .take()
            .unwrap()
            .join()
            .expect("loop runner thread panicked")
    }
}

/// The agent loop runner. Runs on a background OS thread per worker.
pub struct AgentLoopRunner {
    executor: ToolExecutor,
    max_turns: usize,
    max_tokens: u32,
    temperature: f32,
    cancel: CancelToken,
    active_skills: String,
}

impl AgentLoopRunner {
    /// Construct with the current directory as the workspace root.
    pub fn new() -> ExecutorResult<Self> {
        Ok(Self {
            executor: ToolExecutor::new()?,
            max_turns: 16,
            max_tokens: 4096,
            temperature: 0.2,
            cancel: CancelToken::new(),
            active_skills: String::new(),
        })
    }

    /// Construct with an explicit workspace root (useful for tests).
    pub fn with_root(root: PathBuf) -> ExecutorResult<Self> {
        Ok(Self {
            executor: ToolExecutor::with_root(root)?,
            max_turns: 16,
            max_tokens: 4096,
            temperature: 0.2,
            cancel: CancelToken::new(),
            active_skills: String::new(),
        })
    }

    /// Set the maximum number of turns (default 16).
    pub fn with_max_turns(mut self, max_turns: usize) -> Self {
        self.max_turns = max_turns;
        self
    }

    /// Set the maximum tokens per LLM response (default 4096).
    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = max_tokens;
        self
    }

    /// Set the sampling temperature (default 0.2).
    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.temperature = temperature;
        self
    }

    /// Override the cancellation token (useful when the caller wants to share
    /// one `CancelToken` across the loop runner and other cancellation points).
    pub fn with_cancel(mut self, cancel: CancelToken) -> Self {
        self.cancel = cancel;
        self
    }

    /// Set the active skills system-prompt section (bounded to ~4KB).
    pub fn with_active_skills(mut self, section: String) -> Self {
        self.active_skills = section;
        self
    }

    /// Cancel the running loop.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// Spawn the loop on a background OS thread. Returns a [`LoopHandle`] the
    /// UI uses to receive proposed diffs and send accept/reject responses.
    pub fn spawn(
        self,
        provider: Box<dyn LlmProvider>,
        session: crate::types::ChatSession,
        on_event: Box<dyn FnMut(LoopEvent) + Send>,
        wake: WakeCallback,
    ) -> LoopHandle {
        let (diff_tx, diff_rx) = mpsc::channel();
        let (response_tx, response_rx) = mpsc::channel();

        let handle = thread::spawn(move || {
            let mut inner = crate::loop_runner::runner_inner::RunnerInner {
                executor: self.executor,
                max_turns: self.max_turns,
                max_tokens: self.max_tokens,
                temperature: self.temperature,
                cancel: self.cancel,
                active_skills: self.active_skills.clone(),
                diff_tx,
                response_rx,
            };
            inner.run(provider, session, on_event, wake)
        });

        LoopHandle {
            diff_rx,
            response_tx,
            handle: Some(handle),
        }
    }
}

pub(super) const AGENT_ID: u64 = 1;
