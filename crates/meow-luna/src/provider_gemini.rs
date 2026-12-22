//! Gemini `streamGenerateContent` SSE streaming provider.
//!
//! Auth: API key passed as a query parameter `?key=<key>`. Endpoint:
//! `https://generativelanguage.googleapis.com/v1beta/models/{model}:streamGenerateContent?key=<key>`.

use std::io::{BufRead, BufReader};
use std::sync::mpsc::Sender;

use crate::error::LunaError;
use crate::provider::sse_loop;
use crate::provider_bodies::gemini_body;
use crate::types::{CancelToken, ChatRequest, StreamChunk, TokenUsage};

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
            "https://generativelanguage.googleapis.com/v1beta/models/{}:streamGenerateContent?key={}",
            self.model, self.api_key
        );
        let body = gemini_body(&req);

        let resp = ureq::post(&url)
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
                let mut texts = Vec::new();
                if let Some(candidates) = value.get("candidates").and_then(|c| c.as_array()) {
                    for candidate in candidates {
                        if let Some(parts) = candidate
                            .get("content")
                            .and_then(|c| c.get("parts"))
                            .and_then(|p| p.as_array())
                        {
                            for part in parts {
                                if let Some(text) = part.get("text").and_then(|t| t.as_str())
                                    && !text.is_empty()
                                {
                                    texts.push(text.to_string());
                                }
                            }
                        }
                    }
                }
                // Gemini emits one event per candidate-part; join them into one delta.
                let text = if texts.is_empty() {
                    None
                } else {
                    Some(texts.join(""))
                };
                let usage = value.get("usageMetadata").map(|u| TokenUsage {
                    prompt: u
                        .get("promptTokenCount")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as u32,
                    completion: u
                        .get("candidatesTokenCount")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as u32,
                    total: u
                        .get("totalTokenCount")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as u32,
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
        let p = GeminiProvider::new("AIza-test", "gemini-1.5-flash");
        assert_eq!(p.name(), "Gemini");
    }
}
