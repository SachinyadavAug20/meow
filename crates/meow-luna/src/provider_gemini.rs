//! Gemini `streamGenerateContent` SSE streaming provider.
//!
//! Auth: API key passed as a query parameter `?key=<key>`. Endpoint:
//! `https://generativelanguage.googleapis.com/v1beta/models/{model}:streamGenerateContent?key=<key>.
//!
//! Native tool calling: [`crate::provider_bodies::gemini_body`] attaches
//! Gemini `tools` (`functionDeclarations`) to the request body, and the stream
//! below inspects `candidates[0].content.parts[*]` for `functionCall` parts and
//! emits them as [`crate::types::StreamChunk::ToolCallDelta`]s.

use std::io::{BufRead, BufReader};
use std::sync::mpsc::Sender;
use std::time::Duration;

use serde_json::Value;

use crate::error::LunaError;
use crate::provider::send_chunk;
use crate::provider_bodies::gemini_body;
use crate::sse::SseParser;
use crate::types::{CancelToken, ChatRequest, StreamChunk, TokenUsage, ToolCall};

/// Gemini provider: API key (sent as query param) + model.
pub struct GeminiProvider {
    pub api_key: String,
    pub model: String,
}

impl GeminiProvider {
    pub fn new(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: model.into(),
        }
    }
}

impl crate::provider::LlmProvider for GeminiProvider {
    fn name(&self) -> &'static str {
        "Gemini"
    }

    fn stream_chat(
        &self,
        req: ChatRequest,
        tx: Sender<StreamChunk>,
        cancel: CancelToken,
    ) -> Result<(), LunaError> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:streamGenerateContent?alt=sse&key={}",
            self.model, self.api_key
        );
        let body = gemini_body(&req);

        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(60))
            .build();
        let resp = agent
            .post(&url)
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
                    let (text, calls, usage) = gemini_event_chunks(&value);
                    if !text.is_empty() {
                        send_chunk(&tx, StreamChunk::Delta(text), &cancel)?;
                    }
                    for call in calls {
                        send_chunk(&tx, StreamChunk::ToolCallDelta(call), &cancel)?;
                    }
                    if let Some(u) = usage {
                        send_chunk(&tx, StreamChunk::Usage(u), &cancel)?;
                    }
                }
                None => {
                    // Stream ended: signal completion.
                    let _ = tx.send(StreamChunk::Done);
                    return Ok(());
                }
            }
        }
    }
}

/// Extract text deltas, tool-call deltas, and optional usage from one parsed
/// Gemini SSE event value.
///
/// `functionCall` parts are emitted as [`ToolCall`]s with id `gemini-{candidate
/// index}` so downstream tool routing can address them.
fn gemini_event_chunks(value: &Value) -> (String, Vec<ToolCall>, Option<TokenUsage>) {
    let mut text = String::new();
    let mut calls = Vec::new();
    let mut usage = None;
    if let Some(candidates) = value.get("candidates").and_then(|c| c.as_array()) {
        for (idx, candidate) in candidates.iter().enumerate() {
            if let Some(parts) = candidate
                .get("content")
                .and_then(|c| c.get("parts"))
                .and_then(|p| p.as_array())
            {
                for (part_idx, part) in parts.iter().enumerate() {
                    if let Some(t) = part.get("text").and_then(|t| t.as_str()) {
                        text.push_str(t);
                    }
                    if let Some(fc) = part.get("functionCall")
                        && let Some(name) = fc.get("name").and_then(|v| v.as_str())
                    {
                        let args = fc.get("args").map(|v| v.to_string()).unwrap_or_default();
                        calls.push(ToolCall {
                            id: format!("gemini-{idx}-{part_idx}"),
                            name: name.to_string(),
                            arguments: args,
                        });
                    }
                }
            }
        }
    }
    if let Some(u) = value.get("usageMetadata").and_then(usage_from) {
        usage = Some(u);
    }
    (text, calls, usage)
}

/// Extract [`TokenUsage`] from a Gemini `usageMetadata` object.
fn usage_from(value: &Value) -> Option<TokenUsage> {
    Some(TokenUsage {
        prompt: value
            .get("promptTokenCount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32,
        completion: value
            .get("candidatesTokenCount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32,
        total: value
            .get("totalTokenCount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::LlmProvider;

    #[test]
    fn provider_name() {
        let p = GeminiProvider::new("AIza-test", "gemini-1.5-flash");
        assert_eq!(p.name(), "Gemini");
    }

    #[test]
    fn gemini_event_chunks_extracts_function_call_and_text() {
        let value: Value = serde_json::from_str(
            r#"{"candidates":[{"content":{"parts":[{"text":"Calling read_file"},{"functionCall":{"name":"read_file","args":{"path":"src/main.rs"}}},{"text":" done"}]}}]}"#,
        )
        .unwrap();
        let (text, calls, usage) = gemini_event_chunks(&value);
        assert_eq!(text, "Calling read_file done");
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "gemini-0-1");
        assert_eq!(calls[0].name, "read_file");
        assert_eq!(calls[0].arguments, r#"{"path":"src/main.rs"}"#);
        assert!(usage.is_none());
    }

    #[test]
    fn gemini_event_chunks_extracts_usage() {
        let value: Value = serde_json::from_str(
            r#"{"usageMetadata":{"promptTokenCount":10,"candidatesTokenCount":5,"totalTokenCount":15}}"#,
        )
        .unwrap();
        let (_text, _calls, usage) = gemini_event_chunks(&value);
        assert_eq!(
            usage.unwrap(),
            TokenUsage {
                prompt: 10,
                completion: 5,
                total: 15
            }
        );
    }

    #[test]
    fn gemini_event_chunks_multiple_candidates_get_distinct_ids() {
        let value: Value = serde_json::from_str(
            r#"{"candidates":[{"content":{"parts":[{"functionCall":{"name":"a","args":{}}}]}},{"content":{"parts":[{"functionCall":{"name":"b","args":{}}}]}}]}"#,
        )
        .unwrap();
        let (_text, calls, _usage) = gemini_event_chunks(&value);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].id, "gemini-0-0");
        assert_eq!(calls[1].id, "gemini-1-0");
    }
}
