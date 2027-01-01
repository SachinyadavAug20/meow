//! `meow-luna` engine: provider-agnostic streaming AI chat.
//!
//! Business logic layer (no GUI). Owns config, chat session, and the streaming
//! runtime (blocking `ureq` on OS threads via `meow-luna`). Delta distribution
//! to the UI via an `mpsc` channel polled by `EditorView`, plus a wake
//! callback for zero-polling notification.
//!
//! The engine also owns the deterministic Luna control core
//! (`ControlMachine` + `Watchdog`) so the UI can render plan/question/watchdog
//! panels without touching the control logic.

pub mod control_flow;
pub mod engine;
pub mod engine_loop;
pub mod engine_provider;
pub mod engine_sessions;
pub mod engine_stream;
pub mod engine_undo;
pub mod fim;

#[cfg(test)]
mod engine_loop_tests;

pub use engine::{LunaEngine, LunaMode, StreamEvent, ToolTraceEntry};
pub use meow_luna::Policy;
pub use meow_luna::agents::{
    AgentId, AgentRole, ArbitrateVerdict, DomainPolicy, FileLockTable, LockDeniedReason, LockEntry,
    MultiAgentCoordinator, WorkerEvent, WorkerState, WorkerStatus,
};
pub use meow_luna::ai_actions::{
    commit_message_prompt, explain_prompt, fix_diagnostics_prompt, generate_tests_prompt,
    mask_secret, refactor_prompt, review_branch_diff, truncate_context,
};
pub use meow_luna::config::ProviderKind;
pub use meow_luna::control::{
    AgentPhase, ClarifyingQuestion, ControlError, ControlMachine, ControlResult, NodeStatus,
    PlanGraph, PlanNode, Watchdog, WatchdogVerdict,
};
pub use meow_luna::custom_commands::{
    CustomSlashCommand, load_custom_commands, render_custom_command,
};
pub use meow_luna::event::WakeCallback;
pub use meow_luna::human::{
    DraftInput, Stylometrics, compute_stylometrics, draft_reply, generate_voice_skill,
    ingest_folder, redact_secrets,
};
pub use meow_luna::loop_runner::DiffResponse;
pub use meow_luna::media::{
    CaptureError, CaptureKind, CaptureRef, CapturedAsset, ChangedFile, PrMarkdownInput,
    RecordingSession, capture_screenshot, encode_base64, load_image_part, pr_markdown_block,
    start_recording,
};
pub use meow_luna::project_rules::{ProjectRules, load_project_rules};
pub use meow_luna::prompts::{
    CustomPrompt, Prompt, builtin_prompts, discover_custom, render_prompt,
};
pub use meow_luna::provider_profile::ProviderProfile;
pub use meow_luna::proxy::{CompiledPrompt, ProxyBundle, ProxyError, compile};
pub use meow_luna::rag::{
    BM25Index, Chunk, ChunkId, ChunkKind, HybridIndex, Snippet, chunk, embed, tokenize,
};
pub use meow_luna::redaction::redact_secrets as redact_secrets_tool;
pub use meow_luna::security::ContextShield;
pub use meow_luna::session_store::LunaSession;
pub use meow_luna::skills::schema::{SkillManifest, SkillMatch, SkillSource};
pub use meow_luna::skills::{
    CatalogEntry, Marketplace, MarketplaceError, MarketplaceSearch, SkillRegistry,
    active_skills_section,
};
pub use meow_luna::tools::{
    DiffLine, ExecutorError, ExecutorResult, Hunk, ListDirArgs, PendingDiff, ProposeFileEditArgs,
    ReadFileArgs, RunVerificationArgs, SearchWorkspaceArgs, ToolExecutor, VerificationOutcome,
    apply_hunk, parse_unified_diff,
};
pub use meow_luna::types::{ChatMessage, ChatSession, ContentPart, Role};
pub use meow_luna::usage::{UsageRecord, append_record, load_summary};
pub use meow_luna::{LunaConfig, LunaError};
