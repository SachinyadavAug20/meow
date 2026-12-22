//! OpenAI-compatible SSE streaming provider.
//!
//! Covers OpenAI, OpenRouter, Groq, Ollama (`/v1/chat/completions`), vLLM,
//! and llama.cpp — anything speaking the OpenAI chat-completions SSE protocol.
//!
//! Auth: `Authorization: Bearer <key>`. Endpoint: `{base_url}/chat/completions`.

use std::io::{BufRead, BufReader};
use std::sync::mpsc::Sender;
use std::time::Duration;

use crate::error::LunaError;
use crate::provider::{openai_body, sse_loop};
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

        sse_loop(
            reader,
            |value| {
                let delta = value
                    .get("choices")
                    .and_then(|c| c.get(0))
                    .and_then(|c| c.get("delta"));
                let text = delta
                    .and_then(|d| d.get("content"))
                    .and_then(|c| c.as_str())
                    .map(|s| s.to_string());
                // NVIDIA NIM (Nemotron 3.5 Super VL / DeepSeek-R1 / QwQ) emit a
                // separate `reasoning_content` field for internal chain-of-thought.
                // Do NOT dump raw CoT into the final answer, but keep the stream
                // alive: if a turn ends with empty content and non-empty
                // reasoning_content, treat it as a live delta so the stream
                // doesn't fail silently.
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
            },
            tx,
            cancel,
        )
    }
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
