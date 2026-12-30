//! Fill-in-the-Middle (FIM) ghost-completion state and driver for
//! [`LunaEngine`](crate::engine::LunaEngine).
//!
//! FIM is purely opt-in: nothing is requested unless the user has enabled it
//! and the guardrail gate ([`crate::luna::fim::can_run_fim`]) passes. All
//! provider traffic for a FIM turn runs through
//! [`meow_luna::runtime::LunaRuntime`] on background OS threads; deltas are
//! drained each render frame via [`LunaEngine::poll_fim`]. meow-engine stays
//! free of `gpui` — the UI layer calls these methods and notifies itself.

use crate::luna::engine::LunaEngine;
use std::path::Path;

use meow_luna::Policy;
use meow_luna::fim::{FimBlocked, build_fim_prompt, can_run_fim};
use meow_luna::provider::{AnthropicProvider, GeminiProvider, LlmProvider, OpenAiCompatProvider};
use meow_luna::redact_secrets;
use meow_luna::security::ContextShield;
use meow_luna::types::{ChatMessage, ChatRequest, Role};

/// One active inline ghost suggestion.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GhostCompletion {
    /// Buffer the suggestion targets.
    pub buffer_id: usize,
    /// Buffer line the suggestion inserts at.
    pub line: usize,
    /// Buffer column the suggestion inserts at.
    pub col: usize,
    /// Suggested text (cleaned, ready to insert).
    pub text: String,
}

/// Result of [`LunaEngine::request_fim`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FimOutcome {
    /// A request was started; `fim_ghost` holds the placeholder.
    Started,
    /// FIM is blocked for this file/context; no request made.
    Blocked(FimBlocked),
}

impl LunaEngine {
    /// Start a FIM request for the cursor position. Runs the guardrail gate
    /// ([`can_run_fim`]), builds the FIM prompt ([`build_fim_prompt`]),
    /// redacts secrets, and starts a background streaming request. Cancels any
    /// in-flight FIM request first.
    ///
    /// Returns [`FimOutcome::Started`] when a request is in flight, or
    /// [`FimOutcome::Blocked`] with the reason when FIM may not run.
    #[allow(clippy::too_many_arguments)]
    pub fn request_fim(
        &mut self,
        path: &Path,
        fim_enabled: bool,
        prefix: &str,
        suffix: &str,
        language: &str,
        max_chars: usize,
        buffer_id: usize,
        line: usize,
        col: usize,
    ) -> FimOutcome {
        // Guardrail gate: opt-in toggle, provider configured, policy allows
        // AI + provider, and the shield does not block the file.
        let config = &self.config;
        let shield = ContextShield::new();
        if let Err(blocked) = can_run_fim(path, fim_enabled, config, &Policy::load(), &shield) {
            return FimOutcome::Blocked(blocked);
        }

        // Cancel any in-flight FIM request so only the latest cursor position
        // is ever suggested.
        if let Some(id) = self.fim_request_id.take() {
            self.runtime.cancel(id);
        }
        self.fim_rx = None;
        self.fim_ghost = None;

        // Build the FIM prompt (bounded prefix/suffix context), redacting
        // secrets before any outbound provider call.
        let prompt = build_fim_prompt(prefix, suffix, language, max_chars);
        let (prompt, _) = redact_secrets(&prompt);

        // Build the provider from the active profile.
        let profile = match config.profile().cloned() {
            Some(p) => p,
            None => return FimOutcome::Blocked(FimBlocked::NoProvider),
        };
        let key = match profile.api_key() {
            Some(k) => k,
            None => return FimOutcome::Blocked(FimBlocked::NoProvider),
        };
        let provider: Box<dyn LlmProvider> = match profile.kind {
            meow_luna::config::ProviderKind::OpenAiCompat
            | meow_luna::config::ProviderKind::Ollama
            | meow_luna::config::ProviderKind::Nvidia => {
                Box::new(OpenAiCompatProvider::new(profile.base_url(), key))
            }
            meow_luna::config::ProviderKind::Anthropic => Box::new(AnthropicProvider::new(key)),
            meow_luna::config::ProviderKind::Gemini => {
                Box::new(GeminiProvider::new(key, profile.model.clone()))
            }
        };

        let (delta_tx, delta_rx) = std::sync::mpsc::channel::<String>();
        let delta_tx2 = delta_tx.clone();
        // No-op wake: the UI polls [`LunaEngine::poll_fim`] each render frame.
        let wake = std::sync::Arc::new(move || {});

        let request_id = self.runtime.start(
            provider,
            ChatRequest {
                messages: vec![ChatMessage::text(Role::User, prompt)],
                model: profile.model.clone(),
                temperature: 0.2,
                max_tokens: 256,
                tools: Vec::new(),
            },
            Box::new(move |event| {
                if let meow_luna::event::LunaEvent::Delta { text, .. } = event {
                    let _ = delta_tx2.send(text);
                }
            }),
            wake,
        );

        self.fim_request_id = Some(request_id);
        self.fim_rx = Some(delta_rx);
        self.fim_ghost = Some(GhostCompletion {
            buffer_id,
            line,
            col,
            text: String::new(),
        });
        FimOutcome::Started
    }

    /// Drain any deltas from the in-flight FIM stream into [`fim_ghost`].
    /// Returns `true` when the ghost text changed (caller should notify).
    pub fn poll_fim(&mut self) -> bool {
        let Some(rx) = &mut self.fim_rx else {
            return false;
        };
        let Some(ghost) = &mut self.fim_ghost else {
            return false;
        };
        let mut changed = false;
        loop {
            match rx.try_recv() {
                Ok(delta) => {
                    changed = true;
                    ghost.text.push_str(&delta);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
            }
        }
        changed
    }

    /// Dismiss the active ghost suggestion and cancel any in-flight request.
    pub fn dismiss_fim(&mut self) {
        if let Some(id) = self.fim_request_id.take() {
            self.runtime.cancel(id);
        }
        self.fim_rx = None;
        self.fim_ghost = None;
    }

    /// Accept the full ghost suggestion into `buffer`, as a single edit, then
    /// clear the ghost state.
    pub fn accept_fim(&mut self, buffer: &mut meow_core::buffer::Buffer) {
        let Some(ghost) = self.fim_ghost.take() else {
            return;
        };
        if let Some(id) = self.fim_request_id.take() {
            self.runtime.cancel(id);
        }
        self.fim_rx = None;
        let pos = meow_core::Position {
            line: ghost.line,
            col: ghost.col,
        };
        let clamped = buffer.clamp_pos(pos, true);
        buffer.insert_str(clamped, &ghost.text);
    }

    /// Accept the next word of the ghost suggestion (for `Ctrl+Right`),
    /// keeping the remainder live as a new ghost suggestion. Returns the
    /// accepted text.
    pub fn accept_fim_word(&mut self, buffer: &mut meow_core::buffer::Buffer) -> Option<String> {
        let ghost = self.fim_ghost.take()?;
        let (accept, remainder) = meow_luna::fim::next_word_slice(&ghost.text);
        if accept.is_empty() {
            self.fim_ghost = Some(ghost);
            return None;
        }
        let accept = accept.to_string();
        if let Some(id) = self.fim_request_id.take() {
            self.runtime.cancel(id);
        }
        self.fim_rx = None;
        let pos = meow_core::Position {
            line: ghost.line,
            col: ghost.col,
        };
        let clamped = buffer.clamp_pos(pos, true);
        buffer.insert_str(clamped, &accept);
        if !remainder.is_empty() {
            self.fim_ghost = Some(GhostCompletion {
                buffer_id: ghost.buffer_id,
                line: ghost.line,
                col: ghost.col + accept.chars().count(),
                text: remainder.to_string(),
            });
        }
        Some(accept)
    }

    /// Whether a ghost suggestion is currently active for `buffer_id`.
    pub fn fim_ghost_for(&self, buffer_id: usize) -> Option<&GhostCompletion> {
        self.fim_ghost.as_ref().filter(|g| g.buffer_id == buffer_id)
    }

    /// Default FIM debounce (ms).
    pub const FIM_DEBOUNCE_MS: u64 = 300;

    /// Whether enough time has passed since the last keystroke to fire a new
    /// FIM request (debounce).
    pub fn fim_should_request(&self, now: std::time::Instant) -> bool {
        match self.fim_last_change {
            Some(t) => {
                now.duration_since(t) >= std::time::Duration::from_millis(Self::FIM_DEBOUNCE_MS)
            }
            None => true,
        }
    }
}
