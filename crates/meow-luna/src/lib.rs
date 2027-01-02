//! `meow-luna` — provider-agnostic BYOK LLM streaming + plugin event bridge.
//!
//! Pure Rust with zero GUI dependencies: no `gpui`, `tokio`, `rmpv`, or
//! `nvim`. LLM streaming runs on plain OS threads over a blocking `ureq`
//! client (TLS) and deltas flow back through `std::sync::mpsc`. Any LLM API
//! key works — OpenAI, Anthropic, Gemini, Ollama, and any OpenAI-compatible
//! endpoint — because the provider is selected by config, not compiled in.

pub mod agents;
pub mod ai_actions;
pub mod config;
pub mod config_defaults;
pub mod control;
pub mod custom_commands;
pub mod error;
pub mod event;
pub mod fim;
pub mod human;
pub mod loop_runner;
pub mod media;
pub mod project_rules;
pub mod prompts;
pub mod provider;
pub mod provider_anthropic;
pub mod provider_anthropic_tools;
pub mod provider_bodies;
#[cfg(test)]
mod provider_bodies_tests;
pub mod provider_gemini;
pub mod provider_openai;
pub mod provider_openai_bodies;
mod provider_openai_tools;
pub mod provider_profile;
pub mod proxy;
pub mod rag;
pub mod redaction;
pub mod redaction_patterns;
pub mod runtime;
#[cfg(test)]
mod runtime_tests;
pub mod security;
pub mod session_store;
#[cfg(test)]
mod session_store_tests;
pub mod skills;
pub mod sse;
pub mod tools;
pub mod types;
pub mod url_validation;
pub mod usage;

pub use ai_actions::{mask_secret, truncate_context};
pub use config::{LunaConfig, ProviderKind};
pub use custom_commands::{CustomSlashCommand, load_custom_commands, render_custom_command};
pub use error::LunaError;
pub use event::{Counters, LunaEvent, WakeCallback};
pub use human::{
    DraftInput, Stylometrics, compute_stylometrics, draft_reply, generate_voice_skill,
    ingest_folder,
};
pub use media::{
    CaptureError, CaptureKind, CapturedAsset, RecordingSession, capture_screenshot, start_recording,
};
pub use project_rules::{ProjectRules, load_project_rules};
pub use prompts::{CustomPrompt, Prompt, builtin_prompts, discover_custom, render_prompt};
pub use provider_profile::ProviderProfile;
pub use proxy::{CompiledPrompt, ProxyBundle, ProxyError, compile};
pub use rag::{
    BM25Index, BM25Result, Chunk, ChunkId, ChunkKind, Doc, HybridIndex, Snippet, chunk, tokenize,
};
pub use redaction::redact_secrets;
pub use runtime::LunaRuntime;
pub use security::ContextShield;
pub use security::gate::{GateError, OutboundVerdict, SecurityGate};
pub use security::policy::{Policy, effective_local_only};
pub use session_store::{
    DecisionLogEntry, LunaSession, SerializableMessage, SerializableTokenUsage,
};
pub use skills::schema::{SkillManifest, SkillMatch, SkillSource};
pub use skills::{CatalogEntry, Marketplace, MarketplaceError, MarketplaceSearch, SkillRegistry};
pub use tools::{
    ExecutorError, ExecutorResult, PendingDiff, ToolExecutor, VerificationOutcome, apply_hunk,
    parse_unified_diff,
};
pub use types::{
    CancelToken, ChatMessage, ChatRequest, ChatSession, ContentPart, Role, StreamChunk, TokenUsage,
    ToolCall,
};
pub use usage::{UsageRecord, append_record, load_summary};

/// A plugin that receives editor lifecycle events and can mount a panel.
///
/// `meow-luna` itself implements this to stream chat; editor code can register
/// additional plugins to react to buffer open/save/diagnostics without
/// touching editor internals. All methods are optional defaults.
pub trait LunaPlugin: Send + Sync {
    fn name(&self) -> &'static str;

    /// Called when a buffer is opened.
    fn on_buffer_open(&mut self, _path: &str) {}

    /// Called when a buffer is saved.
    fn on_buffer_save(&mut self, _path: &str) {}

    /// Called when diagnostics change for a buffer.
    fn on_diagnostics_changed(&mut self, _path: &str, _count: usize) {}

    /// Optional panel identifier the plugin wants mounted; `None` = none.
    fn register_panel(&self) -> Option<&'static str> {
        None
    }
}
