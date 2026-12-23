//! Provider trait and the shared `send_chunk` helper.
//!
//! Each provider's `stream_chat` runs on a background OS thread: it opens a
//! blocking `ureq` SSE stream, parses frames with [`crate::sse::SseParser`],
//! and forwards [`crate::types::StreamChunk`]s down an `mpsc` sender.
//! Cancellation is checked between frames via [`crate::types::CancelToken`].
//!
//! The per-provider request bodies live in [`crate::provider_bodies`].

use std::sync::mpsc::Sender;

use crate::error::LunaError;
use crate::types::{CancelToken, StreamChunk};

/// Trait implemented by every LLM provider. Object-safe so providers can be
/// stored behind `Box<dyn LlmProvider>` and selected at runtime from config.
pub trait LlmProvider: Send + Sync {
    /// Provider name for logging/UI (never includes the API key).
    fn name(&self) -> &'static str;

    /// Stream a chat completion, sending `StreamChunk`s to `tx`. Check
    /// `cancel` between frames and stop early when it is set.
    fn stream_chat(
        &self,
        req: crate::types::ChatRequest,
        tx: Sender<StreamChunk>,
        cancel: CancelToken,
    ) -> Result<(), LunaError>;
}

/// Send a single chunk, returning early if the channel is disconnected or
/// cancelled.
pub(crate) fn send_chunk(
    tx: &Sender<StreamChunk>,
    chunk: StreamChunk,
    cancel: &CancelToken,
) -> Result<(), LunaError> {
    if cancel.is_cancelled() {
        return Err(LunaError::Cancelled);
    }
    tx.send(chunk)
        .map_err(|_| LunaError::Http("channel closed".to_string()))
}

pub use crate::provider_anthropic::AnthropicProvider;
pub use crate::provider_gemini::GeminiProvider;
pub use crate::provider_openai::OpenAiCompatProvider;
