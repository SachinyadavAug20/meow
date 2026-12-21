//! `meow-luna` engine: provider-agnostic streaming AI chat.
//!
//! Business logic layer (no GUI). Owns config, chat session, and the streaming
//! runtime (blocking `ureq` on OS threads via `meow-luna`). Delta distribution
//! to the UI via an `mpsc` channel polled by `EditorView`, plus a wake
//! callback for zero-polling notification.

pub mod engine;

pub use engine::{LunaEngine, StreamEvent};
pub use meow_luna::config::{ProviderKind, ProviderProfile};
pub use meow_luna::event::WakeCallback;
pub use meow_luna::types::{ChatMessage, ChatSession, Role};
pub use meow_luna::{LunaConfig, LunaError};
