//! `LunaEngine` — orchestrates config, chat session, and streaming deltas.
//! Backed by [`meow_luna::runtime::LunaRuntime`] (blocking `ureq` on OS threads,
//! zero `tokio`). Deltas flow via `mpsc`; `EditorView` drains them via
//! `poll_stream` (in [`crate::luna::engine_stream`]). Live loop persistence
//! is in [`crate::luna::engine_sessions`].

use super::fim::GhostCompletion;
use crate::luna::engine_provider::start_turn;
pub use crate::luna::engine_stream::{StreamEvent, ToolTraceEntry};
use crate::luna::engine_undo::{AppliedDiffBackup, record_accept_backup};
#[cfg(test)]
use crate::luna::engine_undo::{is_tool_result_ok, truncate};
use meow_luna::ProviderProfile;
use meow_luna::config::LunaConfig;
use meow_luna::control::{ControlMachine, Watchdog};
use meow_luna::event::WakeCallback;
use meow_luna::loop_runner::{DiffResponse, LoopHandle};
use meow_luna::provider::LlmProvider;
use meow_luna::runtime::LunaRuntime;
use meow_luna::session_store::SessionStore;
use meow_luna::tools::{PendingDiff, ToolExecutor};
use meow_luna::types::{CancelToken, ChatMessage, ChatSession, Role, TokenUsage};
use std::path::PathBuf;
use std::sync::mpsc;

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
    /// Accumulated token usage from SSE provider streams (falls back to
    /// char/4 estimate when providers don't report usage).
    pub usage: TokenUsage,
    /// Secrets redacted from the in-flight turn's outbound payload, written to
    /// the zero-content usage ledger when the turn completes.
    pub secrets_redacted: usize,
    /// Wall-clock when `start_turn` began this turn; used for ledger latency.
    pub turn_start: Option<std::time::Instant>,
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
    /// Active inline AI ghost-text completion (FIM), if any.
    pub fim_ghost: Option<GhostCompletion>,
    /// In-flight FIM delta stream, if a request is in flight.
    pub fim_rx: Option<std::sync::mpsc::Receiver<String>>,
    /// In-flight FIM request id, for cancellation.
    pub fim_request_id: Option<u64>,
    /// Timestamp of the last Insert-mode keystroke, used to debounce FIM
    /// requests (default 300ms).
    pub fim_last_change: Option<std::time::Instant>,
    pub(crate) runtime: LunaRuntime,
    pub(crate) request_id: Option<u64>,
    /// Test-only provider override (Controlled mode). When set, `start_turn`
    /// uses it instead of building a provider from config. Always `None` in
    /// production.
    pub(crate) test_provider: Option<Box<dyn LlmProvider>>,
    /// Active skills section injected into the system prompt (bounded to ~4KB).
    /// Set by the UI before `start_turn` from `view.luna_ui.skills`.
    pub active_skills_section: String,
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
            usage: TokenUsage::default(),
            secrets_redacted: 0,
            turn_start: None,
            loop_handle: None,
            loop_cancel: None,
            pending_diff: None,
            modified_files: Vec::new(),
            applied_diff_history: Vec::new(),
            fim_ghost: None,
            fim_rx: None,
            fim_request_id: None,
            fim_last_change: None,
            runtime: LunaRuntime::new(),
            request_id: None,
            test_provider: None,
            active_skills_section: String::new(),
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
        // Clean up stream state so a new turn can start cleanly.
        self.streaming = false;
        self.turn_start = None;
        self.secrets_redacted = 0;
        self.rx = None;
        self.wake_rx = None;
        self.loop_handle = None;
        self.loop_cancel = None;
        self.pop_trailing_empty_assistant();
    }
    /// Drain and reset the list of files modified by the live loop.
    pub fn take_modified_files(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.modified_files)
    }

    /// Unique list of files modified by applied Luna diffs this session,
    /// derived from `applied_diff_history` (newest first, deduped).
    pub fn modified_session_files(&self) -> Vec<PathBuf> {
        let mut seen = std::collections::HashSet::new();
        let mut out: Vec<PathBuf> = Vec::new();
        for backup in self.applied_diff_history.iter().rev() {
            if seen.insert(backup.path.clone()) {
                out.push(backup.path.clone());
            }
        }
        out
    }

    /// Whether the configured provider has an API key (env var).
    pub fn is_configured(&self) -> bool {
        self.config.profile().and_then(|p| p.api_key()).is_some()
    }

    /// Validate the BYOK connection config (Local-Only loopback + API key
    /// present) without sending a chat request. Returns a fast status message
    /// or an actionable error. Non-blocking: no network I/O.
    pub fn test_connection(&self) -> Result<String, String> {
        let profile = self
            .config
            .profile()
            .cloned()
            .ok_or_else(|| "no provider profile configured".to_string())?;
        if self.config.is_local_only() {
            meow_luna::url_validation::validate_loopback_url(profile.base_url())
                .map_err(|e| format!("connection test failed: {e}"))?;
        }
        if profile.resolved_api_key().is_none()
            && profile.kind != meow_luna::config::ProviderKind::Ollama
        {
            return Err(format!(
                "no API key configured (set {})",
                profile.kind.env_var()
            ));
        }
        Ok("config valid".to_string())
    }

    /// Context budget (max tokens) for the configured model.
    ///
    /// Defaults: 128_000 for Nemotron / GPT-4o / Claude / Gemini class models,
    /// 32_768 for smaller local Ollama models.
    pub fn context_budget_tokens(model: &str) -> u32 {
        let m = model.to_lowercase();
        if m.contains("ollama")
            || m.contains("llama-3")
            || m.contains("llama-2")
            || m.contains("phi")
            || m.contains("gemma")
        {
            32_768
        } else {
            128_000
        }
    }

    /// Effective total token count: real usage when available, otherwise the
    /// char/4 session estimate.
    pub fn effective_total_tokens(&self) -> u32 {
        if self.usage.total > 0 {
            return self.usage.total;
        }
        let total_chars: usize = self
            .session
            .messages
            .iter()
            .map(|m| m.text_concat().len())
            .sum();
        (total_chars / 4) as u32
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
