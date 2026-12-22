//! `LunaEngine` — orchestrates config, chat session, and streaming deltas.
//!
//! Backed by [`meow_luna::runtime::LunaRuntime`], which runs blocking `ureq`
//! SSE streams on plain OS threads (zero `tokio`). Delta `StreamEvent`s flow
//! back through an `mpsc` channel that `EditorView` drains via `poll_stream`.
//! A wake callback is also wired so the UI can be notified without polling.

use meow_luna::ProviderProfile;
use meow_luna::config::{LunaConfig, ProviderKind};
use meow_luna::control::{ControlMachine, Watchdog};
use meow_luna::event::{LunaEvent, WakeCallback};
use meow_luna::provider::{AnthropicProvider, GeminiProvider, LlmProvider, OpenAiCompatProvider};
use meow_luna::runtime::LunaRuntime;
use meow_luna::tools::ToolExecutor;
use meow_luna::types::{ChatRequest, Role};
use std::sync::mpsc;

/// Inbound event from the background streaming thread.
#[derive(Debug, Clone)]
pub enum StreamEvent {
    Delta(String),
    Done,
    Error(String),
}

/// Execution mode for Luna: `Controlled` (question gate + plan approval
/// required before any file edit) or `Direct Chat` (plain streaming, no
/// deterministic gating).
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
    pub session: meow_luna::types::ChatSession,
    pub streaming: bool,
    pub rx: Option<mpsc::Receiver<StreamEvent>>,
    pub wake_rx: Option<mpsc::Receiver<()>>,
    pub error: Option<String>,
    /// Execution mode: `Controlled` (default) or `Direct Chat`.
    pub luna_mode: LunaMode,
    /// Deterministic control machine driving the question gate + plan DAG.
    pub control: ControlMachine,
    /// Anti-slop watchdog vetting every proposed file edit.
    pub watchdog: Watchdog,
    /// Scoped tool executor for real file operations during execution.
    pub tool_executor: ToolExecutor,
    runtime: LunaRuntime,
    request_id: Option<u64>,
}

impl Default for LunaEngine {
    fn default() -> Self {
        Self::new()
    }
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
        Self {
            config,
            session: meow_luna::types::ChatSession::new(profile.kind.label(), model),
            streaming: false,
            rx: None,
            wake_rx: None,
            error: None,
            luna_mode: LunaMode::Controlled,
            control: ControlMachine::new(),
            watchdog: Watchdog::new(),
            tool_executor: ToolExecutor::new().expect("workspace root accessible"),
            runtime: LunaRuntime::new(),
            request_id: None,
        }
    }

    /// Begin streaming a response to `user_text`. `wake` is invoked by the
    /// runtime on every event so the UI can redraw without polling.
    pub fn start_stream(&mut self, user_text: &str, wake: WakeCallback) {
        self.error = None;
        self.streaming = true;

        self.session
            .messages
            .push(meow_luna::types::ChatMessage::text(
                Role::User,
                user_text.to_string(),
            ));
        // Placeholder assistant message that deltas append to.
        self.session
            .messages
            .push(meow_luna::types::ChatMessage::text(
                Role::Assistant,
                String::new(),
            ));

        let profile = match self.config.profile().cloned() {
            Some(p) => p,
            None => {
                self.error = Some("no provider profile configured".to_string());
                self.streaming = false;
                return;
            }
        };
        let key = match profile.api_key() {
            Some(k) => k,
            None => {
                self.error = Some(format!(
                    "no API key configured (set {})",
                    profile.kind.env_var()
                ));
                self.streaming = false;
                return;
            }
        };

        let provider: Box<dyn LlmProvider> = match profile.kind {
            ProviderKind::OpenAiCompat => {
                Box::new(OpenAiCompatProvider::new(profile.base_url(), key))
            }
            ProviderKind::Anthropic => Box::new(AnthropicProvider::new(key)),
            ProviderKind::Gemini => Box::new(GeminiProvider::new(key, profile.model.clone())),
            ProviderKind::Ollama => Box::new(OpenAiCompatProvider::new(profile.base_url(), key)),
            ProviderKind::Nvidia => Box::new(OpenAiCompatProvider::new(profile.base_url(), key)),
        };

        let req = ChatRequest {
            messages: self.session.messages.clone(),
            model: profile.model.clone(),
            temperature: profile.temperature,
            max_tokens: profile.max_tokens,
        };

        let (events_tx, events_rx) = mpsc::channel();
        let (wake_tx, wake_rx) = mpsc::channel();
        let on_event = move |e: LunaEvent| {
            let se = match e {
                LunaEvent::Delta { text, .. } => StreamEvent::Delta(text),
                LunaEvent::Done { .. } => StreamEvent::Done,
                LunaEvent::Error { error, .. } => StreamEvent::Error(error),
                LunaEvent::Usage { .. } | LunaEvent::ToolCall { .. } => return,
            };
            let _ = events_tx.send(se);
            let _ = wake_tx.send(());
        };

        let request_id = self.runtime.start(provider, req, Box::new(on_event), wake);
        self.request_id = Some(request_id);
        self.rx = Some(events_rx);
        self.wake_rx = Some(wake_rx);
    }

    /// Stop generation mid-stream by flipping the runtime's cancel flag.
    pub fn stop_stream(&mut self) {
        if let Some(id) = self.request_id {
            self.runtime.cancel(id);
        }
    }

    /// Drain the `mpsc` receiver and fold deltas into the session. Returns
    /// `true` if any state changed (caller should `cx.notify()`).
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
                                .push(meow_luna::types::ChatMessage::text(Role::Assistant, text));
                        }
                    }
                }
                Ok(StreamEvent::Done) => {
                    changed = true;
                    self.streaming = false;
                    self.rx = None;
                    self.wake_rx = None;
                    break;
                }
                Ok(StreamEvent::Error(e)) => {
                    changed = true;
                    self.error = Some(e);
                    self.streaming = false;
                    self.rx = None;
                    self.wake_rx = None;
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    changed = true;
                    self.streaming = false;
                    self.rx = None;
                    self.wake_rx = None;
                    break;
                }
            }
        }
        changed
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
    fn engine_starts_unconfigured_without_key() {
        // `OPENAI_API_KEY` is unlikely set in CI; engine should still construct.
        let engine = LunaEngine::new();
        assert!(!engine.streaming);
        assert!(engine.session.messages.is_empty());
    }
}
