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

use std::io::{BufReader, ErrorKind};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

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
            .timeout_read(Duration::from_secs(10))
            .build();
        let resp = match agent
            .post(url)
            .set("x-api-key", &self.api_key)
            .set("anthropic-version", "2023-06-01")
            .set("Content-Type", "application/json")
            .set("Accept", "text/event-stream")
            .send_string(&body.to_string())
        {
            Ok(resp) => resp,
            Err(ureq::Error::Status(code, resp)) => {
                return Err(crate::error::http_status_error(code, resp));
            }
            Err(e) => return Err(LunaError::from(e)),
        };

        let _status = resp.status();
        let reader = BufReader::new(resp.into_reader());
        let mut parser = SseParser::new(reader);
        let mut accumulator = AnthropicToolAccumulator::new();
        // Prompt tokens captured from `message_start`; `message_delta` only
        // reports output tokens, so we carry the prompt count forward to avoid
        // overwriting it with 0.
        let mut last_prompt_tokens: u32 = 0;
        let stream_start = Instant::now();
        loop {
            if cancel.is_cancelled() {
                return Err(LunaError::Cancelled);
            }
            match parser.next_event() {
                Ok(Some(event)) => {
                    if event.data.trim().is_empty() {
                        continue;
                    }
                    // Resilient SSE JSON parsing: skip malformed frames with a
                    // debug note instead of aborting the whole stream.
                    let Ok(value) = serde_json::from_str::<Value>(&event.data) else {
                        continue;
                    };
                    let rtype = value.get("type").and_then(|v| v.as_str());
                    let index = value.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                    match rtype {
                        Some("message_start") => {
                            // Capture input_tokens from message_start.message.usage.
                            if let Some(msg) = value.get("message")
                                && let Some(usage) = msg.get("usage")
                                && let Some(u) = usage_from(usage)
                            {
                                last_prompt_tokens = u.prompt;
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
                                && let Some(mut u) = usage_from(usage)
                            {
                                // message_delta only reports output tokens;
                                // carry the prompt count from message_start so
                                // it is never overwritten with 0.
                                if u.prompt == 0 {
                                    u.prompt = last_prompt_tokens;
                                }
                                send_chunk(&tx, StreamChunk::Usage(u), &cancel)?;
                            }
                        }
                        _ => {}
                    }
                }
                Ok(None) => {
                    // Stream ended: flush any in-flight tool_use blocks, then
                    // signal completion.
                    accumulator.flush_remaining(&tx, &cancel)?;
                    let _ = tx.send(StreamChunk::Done);
                    return Ok(());
                }
                Err(e) if e.kind() == ErrorKind::TimedOut || e.kind() == ErrorKind::WouldBlock => {
                    if stream_start.elapsed() > Duration::from_secs(60) || cancel.is_cancelled() {
                        return Err(LunaError::Sse(format!("stream idle: {e}")));
                    }
                    continue;
                }
                Err(e) => return Err(LunaError::Sse(e.to_string())),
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
