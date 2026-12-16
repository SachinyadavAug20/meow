//! `LunaEngine` — orchestrates config, chat session, and streaming deltas.
//!
//! No GUI dependencies. A background worker thread runs the blocking `ureq`
//! request; delta `StreamEvent`s flow back through an `mpsc` channel that the
//! UI polls every 30 ms. Cancellation is an `Arc<AtomicBool>` checked between
//! SSE chunks so `Stop` aborts generation mid-stream.

use meow_core::luna::{ChatSession, LunaConfig, Message, MessageRole};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

use super::client::{LunaError, stream};

/// Inbound event from the background streaming thread.
#[derive(Debug, Clone)]
pub enum StreamEvent {
    Delta(String),
    Done,
    Error(String),
}

/// Owner of a Luna chat session. `EditorView` (meow-ui) holds one instance and
/// polls `poll_stream` each render frame while a generation is in flight.
pub struct LunaEngine {
    pub config: LunaConfig,
    pub session: ChatSession,
    pub streaming: bool,
    pub cancel: Arc<AtomicBool>,
    pub rx: Option<mpsc::Receiver<StreamEvent>>,
    pub error: Option<String>,
}

impl Default for LunaEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl LunaEngine {
    /// Load `~/.config/meow/luna.toml` (engine-side, since `meow-core` has no
    /// `toml` dep) and build the initial session.
    pub fn new() -> Self {
        let config = load_config();
        let provider = config.provider;
        let model = config.model.clone();
        Self {
            config,
            session: ChatSession::new(provider, model),
            streaming: false,
            cancel: Arc::new(AtomicBool::new(false)),
            rx: None,
            error: None,
        }
    }

    /// Begin streaming a response to `user_text`. Spawns a blocking `ureq`
    /// worker thread and stores the `mpsc` receiver for the UI to poll.
    pub fn start_stream(&mut self, user_text: &str) {
        self.error = None;
        self.streaming = true;
        self.cancel.store(false, Ordering::SeqCst);

        self.session
            .messages
            .push(Message::user(user_text.to_string()));
        // Placeholder assistant message that deltas append to.
        self.session
            .messages
            .push(Message::assistant(String::new()));

        let config = self.config.clone();
        let messages = self.session.messages.clone();
        let cancel = Arc::clone(&self.cancel);
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let key = self.config.api_key().ok_or(LunaError::NotConfigured);

        std::thread::spawn(move || {
            let key = match key {
                Ok(k) => k,
                Err(_) => return,
            };
            let result = stream(&config, &key, &messages, &cancel, |delta| {
                let _ = tx.send(StreamEvent::Delta(delta.to_string()));
            });
            match result {
                Ok(()) => {
                    let _ = tx.send(StreamEvent::Done);
                }
                Err(e) => {
                    let _ = tx.send(StreamEvent::Error(e.to_string()));
                }
            }
        });
    }

    /// Stop generation mid-stream by flipping the cancel flag.
    pub fn stop_stream(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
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
                        Some(Message {
                            role: MessageRole::Assistant,
                            content,
                        }) => {
                            content.push_str(&text);
                        }
                        _ => {
                            self.session.messages.push(Message::assistant(text));
                        }
                    }
                }
                Ok(StreamEvent::Done) => {
                    changed = true;
                    self.streaming = false;
                    self.rx = None;
                    break;
                }
                Ok(StreamEvent::Error(e)) => {
                    changed = true;
                    self.error = Some(e);
                    self.streaming = false;
                    self.rx = None;
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    changed = true;
                    self.streaming = false;
                    self.rx = None;
                    break;
                }
            }
        }
        changed
    }

    /// Whether the configured provider has an API key (env var).
    pub fn is_configured(&self) -> bool {
        self.config.api_key().is_some()
    }
}

/// Read `~/.config/meow/luna.toml` if present, else defaults.
fn load_config() -> LunaConfig {
    if let Some(home) = std::env::var_os("HOME") {
        let path = std::path::Path::new(&home).join(".config/meow/luna.toml");
        if let Ok(contents) = std::fs::read_to_string(&path)
            && let Ok(cfg) = toml::from_str::<LunaConfig>(&contents)
        {
            // Env API key takes precedence over anything in the file: the
            // config stores provider/model/temperature; the key comes from env.
            return cfg;
        }
    }
    LunaConfig::default()
}

/// Validate that a streaming `LlmProvider` key name is non-empty (used by
/// tests and the setup card).
#[cfg(test)]
mod tests {
    use super::*;
    use meow_core::luna::LlmProvider;

    #[test]
    fn engine_starts_unconfigured_without_key() {
        // `OPENAI_API_KEY` is unlikely set in CI; engine should still construct.
        let engine = LunaEngine::new();
        assert!(!engine.streaming);
        assert!(engine.session.messages.is_empty());
    }

    #[test]
    fn provider_defaults_resolve() {
        assert_eq!(LlmProvider::OpenAI.default_model(), "gpt-4o-mini");
        assert!(!LlmProvider::Anthropic.default_model().is_empty());
    }
}
