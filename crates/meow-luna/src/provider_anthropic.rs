//! Anthropic Messages API SSE streaming provider.
//!
//! Auth: `x-api-key: <key>` + `anthropic-version: 2023-06-01`.
//! Endpoint: `https://api.anthropic.com/v1/messages`.
//!
//! Native tool calling: [`crate::provider_bodies::anthropic_body`] attaches
//! Anthropic `tools` to the request body, and the stream below accumulates
//! `content_block_start`/`content_block_delta`/`content_block_stop` `tool_use`
//! fragments via [`crate::provider_anthropic_tools::AnthropicToolAccumulator`]
//! and flushes them as [`crate::types::StreamChunk::ToolCallDelta`]s.

use std::io::{BufRead, BufReader};
use std::sync::mpsc::Sender;
use std::time::Duration;

use serde_json::Value;

use crate::error::LunaError;
use crate::provider::send_chunk;
use crate::provider_anthropic_tools::AnthropicToolAccumulator;
use crate::provider_bodies::anthropic_body;
use crate::sse::SseParser;
use crate::types::{CancelToken, ChatRequest, StreamChunk, TokenUsage};

/// Anthropic Messages API provider.
pub struct AnthropicProvider {
    pub api_key: String,
}

impl AnthropicProvider {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
        }
    }
}

impl crate::provider::LlmProvider for AnthropicProvider {
    fn name(&self) -> &'static str {
        "Anthropic"
    }

    fn stream_chat(
        &self,
        req: ChatRequest,
        tx: Sender<StreamChunk>,
        cancel: CancelToken,
    ) -> Result<(), LunaError> {
        let url = "https://api.anthropic.com/v1/messages";
        let body = anthropic_body(&req);

        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(60))
            .build();
        let resp = agent
            .post(url)
            .set("x-api-key", &self.api_key)
            .set("anthropic-version", "2023-06-01")
            .set("Content-Type", "application/json")
            .set("Accept", "text/event-stream")
            .send_string(&body.to_string())
            .map_err(LunaError::from)?;

        let status = resp.status();
        let reader = BufReader::new(resp.into_reader());
        if status != 200 {
            let body: String = reader
                .lines()
                .map_while(Result::ok)
                .collect::<Vec<_>>()
                .join("\n");
            return Err(LunaError::Http(format!("status {status}: {body}")));
        }

        let mut parser = SseParser::new(reader);
        let mut accumulator = AnthropicToolAccumulator::new();
        loop {
            if cancel.is_cancelled() {
                return Err(LunaError::Cancelled);
            }
            match parser
                .next_event()
                .map_err(|e| LunaError::Sse(e.to_string()))?
            {
                Some(event) => {
                    if event.data.trim().is_empty() {
                        continue;
                    }
                    let value: Value = serde_json::from_str(&event.data)
                        .map_err(|e| LunaError::Json(e.to_string()))?;
                    let rtype = value.get("type").and_then(|v| v.as_str());
                    let index = value.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                    match rtype {
                        Some("message_start") => {
                            // Capture input_tokens from message_start.message.usage.
                            if let Some(msg) = value.get("message")
                                && let Some(usage) = msg.get("usage")
                                && let Some(u) = usage_from(usage)
                            {
                                send_chunk(&tx, StreamChunk::Usage(u), &cancel)?;
                            }
                        }
                        Some("content_block_start") => {
                            let content_block =
                                value.get("content_block").cloned().unwrap_or(Value::Null);
                            accumulator.content_block_start(index, &content_block);
                        }
                        Some("content_block_delta") => {
                            let delta = value.get("delta").cloned().unwrap_or(Value::Null);
                            // Text delta.
                            if delta.get("type").and_then(|t| t.as_str()) == Some("text_delta")
                                && let Some(text) = delta.get("text").and_then(|t| t.as_str())
                                && !text.is_empty()
                            {
                                send_chunk(&tx, StreamChunk::Delta(text.to_string()), &cancel)?;
                            }
                            accumulator.content_block_delta(index, &delta);
                        }
                        Some("content_block_stop") => {
                            accumulator.content_block_stop(index, &tx, &cancel)?;
                        }
                        Some("message_delta") => {
                            if let Some(usage) = value.get("usage")
                                && let Some(u) = usage_from(usage)
                            {
                                send_chunk(&tx, StreamChunk::Usage(u), &cancel)?;
                            }
                        }
                        _ => {}
                    }
                }
                None => {
                    // Stream ended: flush any in-flight tool_use blocks, then
                    // signal completion.
                    accumulator.flush_remaining(&tx, &cancel)?;
                    let _ = tx.send(StreamChunk::Done);
                    return Ok(());
                }
            }
        }
    }
}

/// Extract [`TokenUsage`] from an Anthropic `usage` object.
///
/// `total` is computed as `prompt + completion` since Anthropic does not
/// always emit `total_tokens`.
fn usage_from(value: &Value) -> Option<TokenUsage> {
    let prompt = value
        .get("input_tokens")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let completion = value
        .get("output_tokens")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    Some(TokenUsage {
        prompt,
        completion,
        total: prompt.saturating_add(completion),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::LlmProvider;

    #[test]
    fn provider_name() {
        let p = AnthropicProvider::new("sk-ant-test");
        assert_eq!(p.name(), "Anthropic");
    }
}
