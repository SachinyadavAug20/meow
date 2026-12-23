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

use std::io::{BufRead, BufReader};
use std::sync::mpsc::Sender;
use std::time::Duration;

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
            .timeout_read(Duration::from_secs(60))
            .build();
        let resp = agent
            .post(&url)
            .set("Authorization", &format!("Bearer {}", self.api_key))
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
        let mut accumulator = ToolCallAccumulator::new();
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
                        accumulator.flush(&tx, &cancel)?;
                        let _ = tx.send(StreamChunk::Done);
                        return Ok(());
                    }
                    if event.data.trim().is_empty() {
                        continue;
                    }
                    let value: serde_json::Value = serde_json::from_str(&event.data)
                        .map_err(|e| LunaError::Json(e.to_string()))?;

                    // Text delta + usage (NVIDIA NIM reasoning_content is
                    // folded into the text delta so the stream stays alive).
                    if let Some((text, usage)) = extract_text_and_usage(&value) {
                        if let Some(usage) = usage {
                            crate::provider::send_chunk(&tx, StreamChunk::Usage(usage), &cancel)?;
                        }
                        if let Some(text) = text
                            && !text.is_empty()
                        {
                            crate::provider::send_chunk(&tx, StreamChunk::Delta(text), &cancel)?;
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

                    // Flush completed tool calls when the model signals
                    // finish_reason == "tool_calls".
                    let finish_reason = value
                        .get("choices")
                        .and_then(|c| c.get(0))
                        .and_then(|c| c.get("finish_reason"))
                        .and_then(|v| v.as_str());
                    if finish_reason == Some("tool_calls") {
                        accumulator.flush(&tx, &cancel)?;
                    }
                }
                None => {
                    // Stream ended without an explicit [DONE]: flush anyway.
                    accumulator.flush(&tx, &cancel)?;
                    let _ = tx.send(StreamChunk::Done);
                    return Ok(());
                }
            }
        }
    }
}

/// Extract the text delta (content or NVIDIA NIM reasoning_content) and
/// optional token usage from one OpenAI SSE chunk.
fn extract_text_and_usage(
    value: &serde_json::Value,
) -> Option<(Option<String>, Option<TokenUsage>)> {
    let delta = value
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("delta"));
    let text = delta
        .and_then(|d| d.get("content"))
        .and_then(|c| c.as_str())
        .map(|s| s.to_string());
    let reasoning = delta
        .and_then(|d| d.get("reasoning_content"))
        .and_then(|c| c.as_str())
        .map(|s| s.to_string());
    let text = match (text, reasoning) {
        (Some(t), _) if !t.is_empty() => Some(t),
        (_, Some(r)) if !r.is_empty() => Some(r),
        _ => None,
    };
    let usage = value.get("usage").map(|u| TokenUsage {
        prompt: u.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
        completion: u
            .get("completion_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32,
        total: u.get("total_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
    });
    Some((text, usage))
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
}
