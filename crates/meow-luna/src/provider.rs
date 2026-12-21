//! Provider trait, shared request bodies, and the SSE→`StreamChunk` loop.
//!
//! `LlmProvider::stream_chat` runs on a background OS thread: it opens a
//! blocking `ureq` SSE stream, parses frames with [`crate::sse::SseParser`],
//! and forwards [`crate::types::StreamChunk`]s down an `mpsc` sender.
//! Cancellation is checked between frames via [`crate::types::CancelToken`].

use std::io::BufRead;
use std::sync::mpsc::Sender;

use crate::error::LunaError;
use crate::sse::{SseParser, is_done};
use crate::types::{CancelToken, ChatRequest, StreamChunk, TokenUsage};

/// Trait implemented by every LLM provider. Object-safe so providers can be
/// stored behind `Box<dyn LlmProvider>` and selected at runtime from config.
pub trait LlmProvider: Send + Sync {
    /// Provider name for logging/UI (never includes the API key).
    fn name(&self) -> &'static str;

    /// Stream a chat completion, sending `StreamChunk`s to `tx`. Check
    /// `cancel` between frames and stop early when it is set.
    fn stream_chat(
        &self,
        req: ChatRequest,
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

/// Consume one SSE reader, translating frames into `StreamChunk`s according to
/// the provider's JSON shape. `extract` is called on each parsed `data:` JSON
/// value and should return the text delta (if any) plus optional usage.
pub(crate) fn sse_loop<R: BufRead + Send + 'static>(
    reader: R,
    mut extract: impl FnMut(&serde_json::Value) -> Option<(Option<String>, Option<TokenUsage>)>
    + Send
    + 'static,
    tx: Sender<StreamChunk>,
    cancel: CancelToken,
) -> Result<(), LunaError> {
    let mut parser = SseParser::new(reader);
    loop {
        if cancel.is_cancelled() {
            return Err(LunaError::Cancelled);
        }
        match parser
            .next_event()
            .map_err(|e| LunaError::Sse(e.to_string()))?
        {
            Some(event) => {
                if is_done(&event.data) {
                    let _ = tx.send(StreamChunk::Done);
                    return Ok(());
                }
                if event.data.trim().is_empty() {
                    continue;
                }
                let value: serde_json::Value = serde_json::from_str(&event.data)
                    .map_err(|e| LunaError::Json(e.to_string()))?;
                if let Some((text, usage)) = extract(&value) {
                    if let Some(usage) = usage {
                        send_chunk(&tx, StreamChunk::Usage(usage), &cancel)?;
                    }
                    if let Some(text) = text
                        && !text.is_empty()
                    {
                        send_chunk(&tx, StreamChunk::Delta(text), &cancel)?;
                    }
                }
            }
            None => {
                let _ = tx.send(StreamChunk::Done);
                return Ok(());
            }
        }
    }
}

/// Build an OpenAI-compatible request body.
pub(crate) fn openai_body(req: &ChatRequest) -> serde_json::Value {
    serde_json::json!({
        "model": req.model,
        "messages": req.messages.iter().map(|m| {
            let role = m.role.as_str();
            let content = m.text_concat();
            serde_json::json!({ "role": role, "content": content })
        }).collect::<Vec<_>>(),
        "stream": true,
        "temperature": req.temperature,
        "max_tokens": req.max_tokens,
    })
}

/// Build an Anthropic messages request body.
pub(crate) fn anthropic_body(req: &ChatRequest) -> serde_json::Value {
    let mut system = String::new();
    let messages: Vec<serde_json::Value> = req
        .messages
        .iter()
        .filter_map(|m| match m.role {
            crate::types::Role::System => {
                system = m.text_concat();
                None
            }
            role => Some(serde_json::json!({
                "role": role.as_str(),
                "content": m.text_concat(),
            })),
        })
        .collect();
    serde_json::json!({
        "model": req.model,
        "max_tokens": req.max_tokens,
        "system": system,
        "messages": messages,
        "stream": true,
        "temperature": req.temperature,
    })
}

/// Build a Gemini streamGenerateContent request body.
pub(crate) fn gemini_body(req: &ChatRequest) -> serde_json::Value {
    let mut parts: Vec<serde_json::Value> = Vec::new();
    let mut pending_system = String::new();
    for m in &req.messages {
        match m.role {
            crate::types::Role::System => {
                pending_system = m.text_concat();
            }
            role => {
                let r = match role {
                    crate::types::Role::User => "user",
                    _ => "model",
                };
                let content = if !pending_system.is_empty() {
                    let c = format!("{pending_system}\n{}", m.text_concat());
                    pending_system.clear();
                    c
                } else {
                    m.text_concat()
                };
                parts.push(serde_json::json!({ "role": r, "parts": [{ "text": content }] }));
            }
        }
    }
    serde_json::json!({
        "contents": parts,
        "generationConfig": {
            "temperature": req.temperature,
            "maxOutputTokens": req.max_tokens,
        },
    })
}

pub use crate::provider_anthropic::AnthropicProvider;
pub use crate::provider_gemini::GeminiProvider;
pub use crate::provider_openai::OpenAiCompatProvider;
