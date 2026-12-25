//! Gemini `streamGenerateContent` SSE streaming provider.
//!
//! Auth: API key passed as a query parameter `?key=<key>`. Endpoint:
//! `https://generativelanguage.googleapis.com/v1beta/models/{model}:streamGenerateContent?key=<key>.
//!
//! Native tool calling: [`crate::provider_bodies::gemini_body`] attaches
//! Gemini `tools` (`functionDeclarations`) to the request body, and the stream
//! below inspects `candidates[0].content.parts[*]` for `functionCall` parts and
//! emits them as [`crate::types::StreamChunk::ToolCallDelta`]s.

use std::io::{BufReader, ErrorKind};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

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
        // Send the API key via the `x-goog-api-key` header instead of a
        // `?key=` query param so raw keys never leak into ureq transport
        // errors or logs.
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:streamGenerateContent?alt=sse",
            self.model
        );
        let body = gemini_body(&req);

        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(10))
            .build();
        let resp = match agent
            .post(&url)
            .set("x-goog-api-key", &self.api_key)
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
                Ok(None) => {
                    // Stream ended: signal completion.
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
                        let args = fc
                            .get("args")
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "{}".to_string());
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
