//! Anthropic Messages API SSE streaming provider.
//!
//! Auth: `x-api-key: <key>` + `anthropic-version: 2023-06-01`.
//! Endpoint: `https://api.anthropic.com/v1/messages`.

use std::io::{BufRead, BufReader};
use std::sync::mpsc::Sender;

use crate::error::LunaError;
use crate::provider::sse_loop;
use crate::provider_bodies::anthropic_body;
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

        let resp = ureq::post(url)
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

        sse_loop(
            reader,
            |value| {
                let rtype = value.get("type").and_then(|t| t.as_str());
                let text = if rtype == Some("content_block_delta") {
                    value
                        .get("delta")
                        .and_then(|d| d.get("text"))
                        .and_then(|t| t.as_str())
                        .map(|s| s.to_string())
                } else {
                    None
                };
                let usage = value.get("usage").map(|u| TokenUsage {
                    prompt: u.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                    completion: u.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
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
        let p = AnthropicProvider::new("sk-ant-test");
        assert_eq!(p.name(), "Anthropic");
    }
}
