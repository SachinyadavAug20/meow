//! Event types and the wake callback used by [`LunaRuntime`](crate::runtime::LunaRuntime).

use crate::types::TokenUsage;

/// A wake callback delivered to the UI thread whenever a request emits an
/// event. Same shape as `meow-lsp`'s `WakeCallback` but defined locally so
/// `meow-luna` stays dependency-free.
pub type WakeCallback = std::sync::Arc<dyn Fn() + Send + Sync>;

/// An event emitted by a running request, delivered to the consumer's
/// `on_event` callback.
#[derive(Debug, Clone)]
pub enum LunaEvent {
    Delta {
        request_id: u64,
        text: String,
    },
    /// Incremental reasoning/thinking delta (never sent back in follow-up prompts).
    ThinkingDelta {
        request_id: u64,
        text: String,
    },
    Usage {
        request_id: u64,
        usage: TokenUsage,
    },
    Done {
        request_id: u64,
    },
    Error {
        request_id: u64,
        error: String,
    },
    ToolCall {
        request_id: u64,
        name: String,
        arguments: String,
    },
}

/// Rolling token/cost counters accumulated across all requests.
#[derive(Debug, Clone, Copy, Default)]
pub struct Counters {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
    /// Estimated cost in USD cents (provider-specific rates not applied;
    /// callers multiply by their own rate card).
    pub cost_cents: f64,
}
