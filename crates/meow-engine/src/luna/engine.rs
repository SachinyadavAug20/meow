//! `LunaEngine` — orchestrates config, chat session, and streaming deltas.
//! Backed by [`meow_luna::runtime::LunaRuntime`] (blocking `ureq` on OS threads,
//! zero `tokio`). Deltas flow via `mpsc`; `EditorView` drains them via
//! `poll_stream`. Live loop persistence is in [`crate::luna::engine_sessions`].

use crate::luna::engine_provider::start_turn;
use crate::luna::engine_undo::{
    AppliedDiffBackup, is_tool_result_ok, record_accept_backup, truncate,
};
use meow_luna::ProviderProfile;
use meow_luna::config::LunaConfig;
use meow_luna::control::{ControlMachine, Watchdog};
use meow_luna::event::WakeCallback;
use meow_luna::loop_runner::{DiffResponse, LoopHandle};
use meow_luna::provider::LlmProvider;
use meow_luna::runtime::LunaRuntime;
use meow_luna::session_store::SessionStore;
use meow_luna::tools::{PendingDiff, ToolExecutor};
use meow_luna::types::{CancelToken, ChatMessage, ChatSession, Role};
use std::path::PathBuf;
use std::sync::mpsc;

/// Inbound event from the background streaming thread or the live agent loop.
#[derive(Debug, Clone)]
pub enum StreamEvent {
    /// Incremental text delta from the LLM.
    Delta(String),
    /// A tool call emitted by the LLM (live loop only).
    ToolCall { name: String, arguments: String },
    /// Result of a tool execution fed back to the conversation.
    ToolResult { tool: String, result: String },
    /// A `propose_file_edit` diff awaiting user approval (live loop only).
    DiffProposed(PendingDiff),
    /// An approved diff was applied to disk; the matching open buffer should
    /// be reloaded.
    FileModified(PathBuf),
    /// Stream completed normally (no more tool calls).
    Done,
    /// Stream terminated with an error.
    Error(String),
}

/// A compact, tool-execution trace row rendered in the chat stream.
#[derive(Debug, Clone)]
pub struct ToolTraceEntry {
    pub tool: String,
    pub summary: String,
    pub ok: bool,
    pub output_preview: String,
}

/// Execution mode for Luna.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LunaMode {
    #[default]
    Controlled,
    DirectChat,
}

/// Owner of a Luna chat session. `EditorView` (meow-ui) holds one instance and
/// drains `poll_stream` each render frame while a generation is in flight.
pub struct LunaEngine {
    pub config: LunaConfig,
    pub session: ChatSession,
    pub session_id: String,
    pub session_store: SessionStore,
    pub streaming: bool,
    pub rx: Option<mpsc::Receiver<StreamEvent>>,
    pub wake_rx: Option<mpsc::Receiver<()>>,
    pub error: Option<String>,
    /// Execution mode: `Controlled` (default) or `Direct Chat`.
    pub luna_mode: LunaMode,
    pub control: ControlMachine,
    pub watchdog: Watchdog,
    pub tool_executor: ToolExecutor,
    /// Compact execution traces surfaced in the chat stream (cleared on New
    /// Chat / session load).
    pub tool_traces: Vec<ToolTraceEntry>,
    /// Live agent loop handle (Controlled mode only).
    pub loop_handle: Option<LoopHandle>,
    /// Cancellation token shared with the live loop.
    pub loop_cancel: Option<CancelToken>,
    /// Diff currently awaiting user approval (live loop only).
    pub pending_diff: Option<PendingDiff>,
    /// Files modified by the live loop since the last drain.
    pub modified_files: Vec<PathBuf>,
    /// Bounded history of pre-edit file contents for `Undo Last Edit`.
    pub applied_diff_history: Vec<AppliedDiffBackup>,
    pub(crate) runtime: LunaRuntime,
    pub(crate) request_id: Option<u64>,
    /// Test-only provider override (Controlled mode). When set, `start_turn`
    /// uses it instead of building a provider from config. Always `None` in
    /// production.
    pub(crate) test_provider: Option<Box<dyn LlmProvider>>,
}

impl LunaEngine {
    /// Load `~/.config/meow/luna.toml` and build the initial session.
    pub fn new() -> Self {
        let config = LunaConfig::load();
        let profile = config
            .profile()
            .cloned()
            .unwrap_or(ProviderProfile::default());
        let model = profile.model.clone();
        let root = std::env::current_dir()
            .ok()
            .and_then(|c| c.canonicalize().ok())
            .unwrap_or_else(|| std::env::current_dir().unwrap_or(std::path::PathBuf::from(".")));
        let session_store = SessionStore::open(&root).expect("sessions dir accessible");
        let session = ChatSession::new(profile.kind.label(), model);
        let session_id = session.id.clone();
        Self {
            config,
            session,
            session_id,
            session_store,
            streaming: false,
            rx: None,
            wake_rx: None,
            error: None,
            luna_mode: LunaMode::Controlled,
            control: ControlMachine::new(),
            watchdog: Watchdog::new(),
            tool_executor: ToolExecutor::new().expect("workspace root accessible"),
            tool_traces: Vec::new(),
            loop_handle: None,
            loop_cancel: None,
            pending_diff: None,
            modified_files: Vec::new(),
            applied_diff_history: Vec::new(),
            runtime: LunaRuntime::new(),
            request_id: None,
            test_provider: None,
        }
    }
}

impl Default for LunaEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl LunaEngine {
    /// Backwards-compatible single-entry streaming point.
    pub fn start_stream(&mut self, user_text: &str, wake: WakeCallback) {
        let user_msg = ChatMessage::text(Role::User, user_text.to_string());
        start_turn(self, user_msg, wake);
    }
    /// Respond to a pending diff; accepting snapshots pre-edit bytes for undo.
    pub fn respond_to_diff(&mut self, resp: DiffResponse) {
        // Snapshot the pending diff before accepting, so Undo Last Edit can
        // restore the exact pre-edit file contents.
        if matches!(resp, DiffResponse::Accept)
            && let Some(diff) = self.pending_diff.as_ref()
        {
            record_accept_backup(&mut self.applied_diff_history, diff);
        }
        if let Some(handle) = &self.loop_handle {
            handle.respond(resp);
        }
        self.pending_diff = None;
    }
    /// Stop generation mid-stream: cancel the direct-chat runtime request and
    /// the live loop. If blocked awaiting a `PendingDiff`, reject it so the
    /// background thread exits without hanging.
    pub fn stop_stream(&mut self) {
        if let Some(id) = self.request_id {
            self.runtime.cancel(id);
        }
        if let Some(cancel) = &self.loop_cancel {
            cancel.cancel();
        }
        if self.pending_diff.is_some() {
            if let Some(handle) = &self.loop_handle {
                handle.respond(DiffResponse::Reject("Cancelled by user".into()));
            }
            self.pending_diff = None;
        }
    }
    /// Drain the `mpsc` receiver and fold live loop events into the session.
    /// Returns `true` if any state changed (caller should `cx.notify()`).
    pub fn poll_stream(&mut self) -> bool {
        let mut changed = false;
        let rx = match &mut self.rx {
            Some(rx) => rx,
            None => return false,
        };
        loop {
            match rx.try_recv() {
                Ok(StreamEvent::Delta(text)) => {
                    changed = true;
                    match self.session.messages.last_mut() {
                        Some(msg) if msg.role == Role::Assistant => {
                            msg.push_text(&text);
                        }
                        _ => {
                            self.session
                                .messages
                                .push(ChatMessage::text(Role::Assistant, text));
                        }
                    }
                }
                Ok(StreamEvent::ToolCall { name, arguments }) => {
                    changed = true;
                    self.tool_traces.push(ToolTraceEntry {
                        tool: name.clone(),
                        summary: format!("{name} · {args}", args = truncate(&arguments, 80)),
                        ok: true,
                        output_preview: String::new(),
                    });
                }
                Ok(StreamEvent::ToolResult { tool, result }) => {
                    changed = true;
                    let ok = is_tool_result_ok(&result);
                    self.tool_traces.push(ToolTraceEntry {
                        tool,
                        summary: "result".to_string(),
                        ok,
                        output_preview: truncate(&result, 240),
                    });
                }
                Ok(StreamEvent::DiffProposed(diff)) => {
                    changed = true;
                    self.pending_diff = Some(diff);
                }
                Ok(StreamEvent::FileModified(path)) => {
                    changed = true;
                    self.modified_files.push(path);
                }
                Ok(StreamEvent::Done) => {
                    changed = true;
                    self.streaming = false;
                    self.rx = None;
                    self.wake_rx = None;
                    self.loop_handle = None;
                    self.loop_cancel = None;
                    let _ = self.save_current_session();
                    break;
                }
                Ok(StreamEvent::Error(e)) => {
                    changed = true;
                    self.error = Some(e);
                    self.streaming = false;
                    self.rx = None;
                    self.wake_rx = None;
                    self.loop_handle = None;
                    self.loop_cancel = None;
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    changed = true;
                    self.streaming = false;
                    self.rx = None;
                    self.wake_rx = None;
                    self.loop_handle = None;
                    self.loop_cancel = None;
                    break;
                }
            }
        }
        changed
    }

    /// Drain and reset the list of files modified by the live loop.
    pub fn take_modified_files(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.modified_files)
    }

    /// Whether the configured provider has an API key (env var).
    pub fn is_configured(&self) -> bool {
        self.config.profile().and_then(|p| p.api_key()).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_respects_utf8_boundary() {
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("hello world", 5), "hello");
        assert_eq!(truncate("héllo", 3), "hél");
    }

    #[test]
    fn is_tool_result_ok_classifies_outcomes() {
        assert!(is_tool_result_ok("Applied"));
        assert!(is_tool_result_ok(
            "exit=Some(0) passed=true stdout=ok stderr="
        ));
        assert!(!is_tool_result_ok("Rejected: not aligned"));
        assert!(!is_tool_result_ok("Apply failed: io error"));
        assert!(!is_tool_result_ok("Tool error: unknown tool: xyz"));
    }
}
