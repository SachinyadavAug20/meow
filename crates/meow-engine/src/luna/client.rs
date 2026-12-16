//! Blocking streaming HTTP client for the three LLM providers.
//!
//! Runs on a dedicated `std::thread` (never the GPUI 120 FPS thread). Reads
//! SSE line-by-line and invokes `on_delta` for every text chunk. `ureq` is a
//! blocking client — zero `tokio` runtime added.

use std::io::{BufRead, BufReader, Read};
use std::sync::{Arc, atomic::Ordering};

use meow_core::luna::{LlmProvider, LunaConfig, Message};

use std::sync::atomic::AtomicBool;

#[derive(Debug)]
pub enum LunaError {
    NotConfigured,
    Http(String),
    Sse(String),
    Json(String),
}

impl std::fmt::Display for LunaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LunaError::NotConfigured => write!(f, "no API key configured"),
            LunaError::Http(e) => write!(f, "HTTP error: {e}"),
            LunaError::Sse(e) => write!(f, "SSE read error: {e}"),
            LunaError::Json(e) => write!(f, "JSON parse error: {e}"),
        }
    }
}

impl std::error::Error for LunaError {}

/// Consume `resp` once: check HTTP status, returning a buffered line reader on
/// success or an `LunaError::Http` with the body on failure.
fn check_status(resp: ureq::Response) -> Result<BufReader<Box<dyn Read + Send + Sync>>, LunaError> {
    let status = resp.status();
    let reader = BufReader::new(resp.into_reader());
    if status != 200 {
        let body: String = reader.lines().map_while(Result::ok).collect();
        return Err(LunaError::Http(format!("status {status}: {body}")));
    }
    Ok(reader)
}

/// Stream a chat completion, invoking `on_delta` for each text chunk. Checks
/// `cancel` between chunks so `Stop` aborts mid-stream. `key` is the resolved
/// API key (caller verifies presence before calling).
pub fn stream<F>(
    config: &LunaConfig,
    key: &str,
    messages: &[Message],
    cancel: &Arc<AtomicBool>,
    mut on_delta: F,
) -> Result<(), LunaError>
where
    F: FnMut(&str),
{
    match config.provider {
        LlmProvider::OpenAI => stream_openai(config, key, messages, cancel, &mut on_delta),
        LlmProvider::Anthropic => stream_anthropic(config, key, messages, cancel, &mut on_delta),
        LlmProvider::Gemini => stream_gemini(config, key, messages, cancel, &mut on_delta),
    }
}

/// POST to an OpenAI-compatible endpoint (`/v1/chat/completions`).
fn stream_openai<F>(
    config: &LunaConfig,
    key: &str,
    messages: &[Message],
    cancel: &Arc<AtomicBool>,
    on_delta: &mut F,
) -> Result<(), LunaError>
where
    F: FnMut(&str),
{
    let url = format!("{}/chat/completions", config.base_url());

    let oa_messages: Vec<serde_json::Value> = messages
        .iter()
        .map(|m| {
            let role = match m.role {
                meow_core::luna::MessageRole::System => "system",
                meow_core::luna::MessageRole::User => "user",
                meow_core::luna::MessageRole::Assistant => "assistant",
            };
            serde_json::json!({ "role": role, "content": m.content })
        })
        .collect();

    let body = serde_json::json!({
        "model": config.model,
        "messages": oa_messages,
        "stream": true,
        "temperature": config.temperature,
        "max_tokens": config.max_tokens,
    });

    let resp = ureq::post(&url)
        .set("Authorization", &format!("Bearer {key}"))
        .set("Content-Type", "application/json")
        .set("Accept", "text/event-stream")
        .send_string(&body.to_string())
        .map_err(|e| LunaError::Http(e.to_string()))?;
    let reader = check_status(resp)?;
    for line in reader.lines() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        let line = line.map_err(|e| LunaError::Sse(e.to_string()))?;
        let line = line.trim();
        let Some(data) = line.strip_prefix("data: ") else {
            continue;
        };
        if data == "[DONE]" {
            break;
        }
        let value: serde_json::Value =
            serde_json::from_str(data).map_err(|e| LunaError::Json(e.to_string()))?;
        if let Some(content) = value
            .get("choices")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("delta"))
            .and_then(|d| d.get("content"))
            .and_then(|c| c.as_str())
        {
            on_delta(content);
        }
    }
    Ok(())
}

/// POST to Anthropic `/v1/messages`.
fn stream_anthropic<F>(
    config: &LunaConfig,
    key: &str,
    messages: &[Message],
    cancel: &Arc<AtomicBool>,
    on_delta: &mut F,
) -> Result<(), LunaError>
where
    F: FnMut(&str),
{
    let url = "https://api.anthropic.com/v1/messages";

    let mut system = String::new();
    let mut msg_list = Vec::new();
    for m in messages {
        match m.role {
            meow_core::luna::MessageRole::System => system = m.content.clone(),
            role => {
                let r = match role {
                    meow_core::luna::MessageRole::User => "user",
                    meow_core::luna::MessageRole::Assistant => "assistant",
                    _ => "user",
                };
                msg_list.push(serde_json::json!({ "role": r, "content": m.content }));
            }
        }
    }

    let body = serde_json::json!({
        "model": config.model,
        "max_tokens": config.max_tokens,
        "system": system,
        "messages": msg_list,
        "stream": true,
    });

    let resp = ureq::post(url)
        .set("x-api-key", key)
        .set("anthropic-version", "2023-06-01")
        .set("Content-Type", "application/json")
        .set("Accept", "text/event-stream")
        .send_string(&body.to_string())
        .map_err(|e| LunaError::Http(e.to_string()))?;
    let reader = check_status(resp)?;
    for line in reader.lines() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        let line = line.map_err(|e| LunaError::Sse(e.to_string()))?;
        let line = line.trim();
        let Some(data) = line.strip_prefix("data: ") else {
            continue;
        };
        if data == "[DONE]" {
            break;
        }
        let value: serde_json::Value =
            serde_json::from_str(data).map_err(|e| LunaError::Json(e.to_string()))?;
        if let (Some("content_block_delta"), Some(text)) = (
            value.get("type").and_then(|t| t.as_str()),
            value
                .get("delta")
                .and_then(|d| d.get("text"))
                .and_then(|t| t.as_str()),
        ) {
            on_delta(text);
        }
    }
    Ok(())
}

/// POST to Gemini `:streamGenerateContent`.
fn stream_gemini<F>(
    config: &LunaConfig,
    key: &str,
    messages: &[Message],
    cancel: &Arc<AtomicBool>,
    on_delta: &mut F,
) -> Result<(), LunaError>
where
    F: FnMut(&str),
{
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:streamGenerateContent?key={key}",
        config.model
    );

    let mut parts: Vec<serde_json::Value> = Vec::new();
    let mut pending_system = String::new();
    for m in messages {
        match m.role {
            meow_core::luna::MessageRole::System => {
                pending_system = m.content.clone();
            }
            role => {
                let r = match role {
                    meow_core::luna::MessageRole::User => "user",
                    _ => "model",
                };
                let content = if !pending_system.is_empty() {
                    let c = format!("{pending_system}\n{}", m.content);
                    pending_system.clear();
                    c
                } else {
                    m.content.clone()
                };
                parts.push(serde_json::json!({ "role": r, "parts": [{ "text": content }] }));
            }
        }
    }

    let body = serde_json::json!({
        "contents": parts,
        "generationConfig": {
            "temperature": config.temperature,
            "maxOutputTokens": config.max_tokens,
        },
    });

    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .send_string(&body.to_string())
        .map_err(|e| LunaError::Http(e.to_string()))?;
    let reader = check_status(resp)?;
    for line in reader.lines() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        let line = line.map_err(|e| LunaError::Sse(e.to_string()))?;
        let line = line.trim();
        let data = line.strip_prefix("data: ").unwrap_or(line);
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        let value: serde_json::Value =
            serde_json::from_str(data).map_err(|e| LunaError::Json(e.to_string()))?;
        let mut texts = Vec::new();
        if let Some(candidates) = value.get("candidates").and_then(|c| c.as_array()) {
            for candidate in candidates {
                if let Some(parts) = candidate
                    .get("content")
                    .and_then(|c| c.get("parts"))
                    .and_then(|p| p.as_array())
                {
                    for part in parts {
                        if let Some(text) = part.get("text").and_then(|t| t.as_str()) {
                            texts.push(text.to_string());
                        }
                    }
                }
            }
        }
        for text in texts {
            on_delta(&text);
        }
    }
    Ok(())
}
