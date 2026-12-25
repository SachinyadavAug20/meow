//! OpenAI-compatible SSE streaming provider.
//!
//! Covers OpenAI, OpenRouter, Groq, Ollama (`/v1/chat/completions`), vLLM,
//! and llama.cpp — anything speaking the OpenAI chat-completions SSE protocol.
//!
//! Auth: `Authorization: Bearer <key>`. Endpoint: `{base_url}/chat/completions`.
//!
//! Native function calling: the request body (built by [`crate::provider::openai_body`])
//! carries `"tools"` + `"tool_choice": "auto"`, and `choices[0].delta.tool_calls`
//! SSE fragments are accumulated via [`crate::provider_openai_tools::ToolCallAccumulator`]
//! and flushed as [`crate::types::StreamChunk::ToolCallDelta`]s.

use std::io::{BufReader, ErrorKind};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use crate::error::LunaError;
use crate::provider_openai_bodies::openai_body;
use crate::provider_openai_tools::ToolCallAccumulator;
use crate::sse::{SseParser, is_done};
use crate::types::{CancelToken, ChatRequest, StreamChunk, TokenUsage};

/// OpenAI-compatible provider: base URL + API key.
pub struct OpenAiCompatProvider {
    pub base_url: String,
    pub api_key: String,
}

impl OpenAiCompatProvider {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: api_key.into(),
        }
    }
}

impl crate::provider::LlmProvider for OpenAiCompatProvider {
    fn name(&self) -> &'static str {
        "OpenAI Compatible"
    }

    fn stream_chat(
        &self,
        req: ChatRequest,
        tx: Sender<StreamChunk>,
        cancel: CancelToken,
    ) -> Result<(), LunaError> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let body = openai_body(&req);

        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            // Per-read timeout: stalled streams surface a TimedOut error so we
            // can re-check cancel within a few seconds instead of waiting 60s.
            .timeout_read(Duration::from_secs(10))
            .build();
        // Match non-2xx `Status` explicitly so we can read and surface the
        // JSON error body (with redacted query params) instead of dropping it.
        let resp = match agent
            .post(&url)
            .set("Authorization", &format!("Bearer {}", self.api_key))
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
        let mut accumulator = ToolCallAccumulator::new();
        let stream_start = Instant::now();
        loop {
            if cancel.is_cancelled() {
                return Err(LunaError::Cancelled);
            }
            // Shorter per-read timeout (set via timeout_read above) lets us
            // surface cancel within a few seconds on stalled streams. Retry
            // TimedOut/WouldBlock reads up to the 60s overall idle limit.
            match parser.next_event() {
                Ok(Some(event)) => {
                    if is_done(&event.data) {
                        accumulator.flush(&tx, &cancel)?;
                        let _ = tx.send(StreamChunk::Done);
                        return Ok(());
                    }
                    if event.data.trim().is_empty() {
                        continue;
                    }
                    // Resilient SSE JSON parsing: skip malformed frames with a
                    // debug note instead of aborting the whole stream.
                    let Ok(value) = serde_json::from_str::<serde_json::Value>(&event.data) else {
                        continue;
                    };

                    // Text delta, reasoning delta, and usage from one SSE chunk.
                    // NVIDIA NIM emits `reasoning_content`; some OpenAI-compatible
                    // / vLLM endpoints emit `reasoning` alongside `reasoning_content`.
                    if let Some((content_delta, reasoning_delta, usage)) =
                        extract_text_and_usage(&value)
                    {
                        if let Some(usage) = usage {
                            crate::provider::send_chunk(&tx, StreamChunk::Usage(usage), &cancel)?;
                        }
                        if let Some(r) = reasoning_delta
                            && !r.is_empty()
                        {
                            crate::provider::send_chunk(
                                &tx,
                                StreamChunk::ThinkingDelta(r),
                                &cancel,
                            )?;
                        }
                        if let Some(t) = content_delta
                            && !t.is_empty()
                        {
                            crate::provider::send_chunk(&tx, StreamChunk::Delta(t), &cancel)?;
                        }
                    }

                    // Accumulate delta.tool_calls fragments per index.
                    if let Some(tool_calls) = value
                        .get("choices")
                        .and_then(|c| c.get(0))
                        .and_then(|c| c.get("delta"))
                        .and_then(|d| d.get("tool_calls"))
                        .and_then(|t| t.as_array())
                    {
                        accumulator.feed(tool_calls);
                    }

                    // Flush completed tool calls on any finish reason (some
                    // providers emit delta.tool_calls followed by
                    // finish_reason: "stop" or "length" rather than "tool_calls").
                    // accumulator.flush is idempotent and clears its buffer.
                    let finish_reason = value
                        .get("choices")
                        .and_then(|c| c.get(0))
                        .and_then(|c| c.get("finish_reason"))
                        .and_then(|v| v.as_str());
                    if finish_reason.is_some() {
                        accumulator.flush(&tx, &cancel)?;
                    }
                }
                Ok(None) => {
                    // Stream ended without an explicit [DONE]: flush anyway.
                    accumulator.flush(&tx, &cancel)?;
                    let _ = tx.send(StreamChunk::Done);
                    return Ok(());
                }
                Err(e) if e.kind() == ErrorKind::TimedOut || e.kind() == ErrorKind::WouldBlock => {
                    if stream_start.elapsed() > Duration::from_secs(60) || cancel.is_cancelled() {
                        return Err(LunaError::Sse(format!("stream idle: {e}")));
                    }
                    // Retry the read; cancel is re-checked at the top of the
                    // loop so Stop aborts within a few seconds.
                    continue;
                }
                Err(e) => return Err(LunaError::Sse(e.to_string())),
            }
        }
    }
}

/// Extract the content delta, reasoning delta, and optional token usage from
/// one OpenAI SSE chunk.
///
/// Returns `(content_delta, reasoning_delta, usage)`. Reasoning is read from
/// `reasoning_content` (NVIDIA NIM) with `reasoning` as a fallback field name
/// used by some OpenAI-compatible / vLLM endpoints.
fn extract_text_and_usage(
    value: &serde_json::Value,
) -> Option<(Option<String>, Option<String>, Option<TokenUsage>)> {
    let delta = value
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("delta"));
    let content = delta
        .and_then(|d| d.get("content"))
        .and_then(|c| c.as_str())
        .map(|s| s.to_string());
    let reasoning = delta
        .and_then(|d| d.get("reasoning_content"))
        .and_then(|c| c.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            delta
                .and_then(|d| d.get("reasoning"))
                .and_then(|c| c.as_str())
                .map(|s| s.to_string())
        });
    let usage = value.get("usage").map(|u| TokenUsage {
        prompt: u.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
        completion: u
            .get("completion_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32,
        total: u.get("total_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
    });
    Some((content, reasoning, usage))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::LlmProvider;

    #[test]
    fn provider_name() {
        let p = OpenAiCompatProvider::new("https://api.example.com/v1", "sk-test");
        assert_eq!(p.name(), "OpenAI Compatible");
    }

    fn chunk(content: Option<&str>, reasoning: Option<&str>) -> serde_json::Value {
        let mut delta = serde_json::json!({});
        if let Some(c) = content {
            delta.as_object_mut().unwrap().insert(
                "content".to_string(),
                serde_json::Value::String(c.to_string()),
            );
        }
        if let Some(r) = reasoning {
            delta.as_object_mut().unwrap().insert(
                "reasoning_content".to_string(),
                serde_json::Value::String(r.to_string()),
            );
        }
        serde_json::json!({
            "choices": [{"delta": delta}]
        })
    }

    #[test]
    fn extract_reasoning_content_emits_thinking_delta_never_delta() {
        let value = chunk(None, Some("let me think"));
        let (content, reasoning, _usage) = extract_text_and_usage(&value).unwrap();
        assert_eq!(content, None);
        assert_eq!(reasoning, Some("let me think".to_string()));
    }

    #[test]
    fn extract_content_emits_delta() {
        let value = chunk(Some("hello"), None);
        let (content, reasoning, _usage) = extract_text_and_usage(&value).unwrap();
        assert_eq!(content, Some("hello".to_string()));
        assert_eq!(reasoning, None);
    }

    #[test]
    fn extract_both_keeps_content_and_reasoning_separate() {
        let value = chunk(Some("visible answer"), Some("thinking tokens"));
        let (content, reasoning, _usage) = extract_text_and_usage(&value).unwrap();
        assert_eq!(content, Some("visible answer".to_string()));
        assert_eq!(reasoning, Some("thinking tokens".to_string()));
    }

    #[test]
    fn extract_reasoning_fallback_field_name() {
        let mut delta = serde_json::json!({});
        delta.as_object_mut().unwrap().insert(
            "reasoning".to_string(),
            serde_json::Value::String("fallback thinking".to_string()),
        );
        let value = serde_json::json!({
            "choices": [{"delta": delta}]
        });
        let (_content, reasoning, _usage) = extract_text_and_usage(&value).unwrap();
        assert_eq!(reasoning, Some("fallback thinking".to_string()));
    }

    #[test]
    fn extract_usage() {
        let value = serde_json::json!({
            "choices": [{"delta": {}}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 20, "total_tokens": 30}
        });
        let (_content, _reasoning, usage) = extract_text_and_usage(&value).unwrap();
        assert_eq!(
            usage.unwrap(),
            TokenUsage {
                prompt: 10,
                completion: 20,
                total: 30
            }
        );
    }
}
