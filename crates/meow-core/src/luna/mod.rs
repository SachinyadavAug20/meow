//! `meow-luna` data model: provider-agnostic AI chat primitives.
//!
//! Pure Rust with zero GUI dependencies. Config, messages, sessions, context
//! pills, and proposed edits all live here so they can be serialized and
//! reasoned about without the UI layer.

pub mod config;
pub mod edit;
pub mod message;

pub use config::{LlmProvider, LunaConfig, OPENAI_DEFAULT_BASE_URL};
pub use edit::{ApplyResult, ProposedEdit};
pub use message::{ChatSession, ContextPill, ContextPillKind, Message, MessageRole};
