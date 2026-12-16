//! `meow-luna` engine: provider-agnostic streaming AI chat.
//!
//! Business logic layer (no GUI). Owns config, chat session, the streaming
//! HTTP client on a background worker thread, and delta distribution to the UI
//! via an `mpsc` channel polled by `EditorView`.

pub mod client;
pub mod engine;

pub use client::LunaError;
pub use engine::{LunaEngine, StreamEvent};
