//! Shared Anthropic / Gemini request bodies.
//!
//! Extracted from [`crate::provider`] so that file stays under the LOC cap.
//! OpenAI-compatible bodies live in [`crate::provider_openai_bodies`].

use crate::types::{ChatRequest, Role};

/// Convert one OpenAI-compatible tool schema
/// (`{ "type": "function", "function": { "name", "description", "parameters" } }`)
/// into the pieces each provider expects. Returns `None` when the shape is
/// malformed (callers skip such tools).
fn tool_function(tool: &serde_json::Value) -> Option<(String, String, serde_json::Value)> {
    let function = tool.get("function")?;
    let name = function.get("name")?.as_str()?.to_string();
    let description = function
        .get("description")
        .and_then(|d| d.as_str())
        .unwrap_or("")
        .to_string();
    let parameters = function
        .get("parameters")
        .cloned()
        .unwrap_or(serde_json::json!({}));
    Some((name, description, parameters))
}

/// Build an Anthropic messages request body.
///
/// When `req.tools` is non-empty, OpenAI-compatible tool schemas are converted
/// into Anthropic `tools: [{ "name", "description", "input_schema" }]` and
/// attached so the model emits native `tool_use` content blocks.
///
/// Native multi-turn tool calls:
/// * Assistant messages carrying `tool_calls` serialize `content` as an array
///   of `text` + `tool_use` blocks.
/// * `Role::Tool` messages with a `tool_call_id` serialize as a user message
///   whose content is a `tool_result` block (`tool_use_id`, `content`).
/// * `Role::Tool` messages without a `tool_call_id` fall back to a
///   `[Tool Result]: ...` prefixed user message for backwards compatibility
///   with old saved sessions.
pub(crate) fn anthropic_body(req: &ChatRequest) -> serde_json::Value {
    let mut system = String::new();
    let messages: Vec<serde_json::Value> = req
        .messages
        .iter()
        .filter_map(|m| match m.role {
            Role::System => {
                system = m.text_concat();
                None
            }
            Role::Assistant if !m.tool_calls.is_empty() => {
                let mut blocks: Vec<serde_json::Value> = Vec::new();
                if !m.text_concat().is_empty() {
                    blocks.push(serde_json::json!({ "type": "text", "text": m.text_concat() }));
                }
                for call in &m.tool_calls {
                    let input: serde_json::Value =
                        serde_json::from_str(&call.arguments).unwrap_or(serde_json::json!({}));
                    blocks.push(serde_json::json!({
                        "type": "tool_use",
                        "id": call.id,
                        "name": call.name,
                        "input": input,
                    }));
                }
                Some(serde_json::json!({ "role": "assistant", "content": blocks }))
            }
            Role::Tool if m.tool_call_id.is_some() => Some(serde_json::json!({
                "role": "user",
                "content": serde_json::json!([{
                    "type": "tool_result",
                    "tool_use_id": m.tool_call_id,
                    "content": m.text_concat(),
                }]),
            })),
            Role::Tool => Some(serde_json::json!({
                "role": "user",
                "content": format!("[Tool Result]: {}", m.text_concat()),
            })),
            role => Some(serde_json::json!({
                "role": role.as_str(),
                "content": m.text_concat(),
            })),
        })
        .collect();
    let mut body = serde_json::json!({
        "model": req.model,
        "max_tokens": req.max_tokens,
        "system": system,
        "messages": messages,
        "stream": true,
        "temperature": req.temperature,
    });
    if !req.tools.is_empty() {
        let tools: Vec<serde_json::Value> = req
            .tools
            .iter()
            .filter_map(|t| {
                let (name, description, input_schema) = tool_function(t)?;
                Some(serde_json::json!({
                    "name": name,
                    "description": description,
                    "input_schema": input_schema,
                }))
            })
            .collect();
        body.as_object_mut().unwrap().insert(
            "tools".to_string(),
            serde_json::to_value(tools).unwrap_or_default(),
        );
    }
    body
}

/// Build a Gemini streamGenerateContent request body.
///
/// Native multi-turn tool calls:
/// * Assistant messages carrying `tool_calls` serialize `functionCall` parts
///   on the `model` role.
/// * `Role::Tool` messages serialize as `functionResponse` parts on the `user`
///   role (Gemini requires alternating user/model turns, so tool results go to
///   `user`).
///
/// The old bug where `Role::Tool` mapped to `"role": "model"` (breaking
/// Gemini's alternating-turn validation) is fixed: tool messages now go to
/// `"role": "user"`.
pub(crate) fn gemini_body(req: &ChatRequest) -> serde_json::Value {
    let mut pending_system = String::new();
    let mut contents: Vec<serde_json::Value> = Vec::new();
    for m in &req.messages {
        match m.role {
            Role::System => {
                pending_system = m.text_concat();
            }
            Role::Assistant if !m.tool_calls.is_empty() => {
                let mut parts: Vec<serde_json::Value> = Vec::new();
                if !m.text_concat().is_empty() {
                    parts.push(serde_json::json!({ "text": m.text_concat() }));
                }
                for call in &m.tool_calls {
                    let args: serde_json::Value =
                        serde_json::from_str(&call.arguments).unwrap_or(serde_json::json!({}));
                    parts.push(serde_json::json!({
                        "functionCall": { "name": call.name, "args": args },
                    }));
                }
                contents.push(serde_json::json!({ "role": "model", "parts": parts }));
            }
            Role::Tool if m.tool_call_id.is_some() => {
                let response: serde_json::Value = serde_json::from_str(&m.text_concat())
                    .unwrap_or(serde_json::json!({ "result": m.text_concat() }));
                contents.push(serde_json::json!({
                    "role": "user",
                    "parts": [{
                        "functionResponse": {
                            "name": m.tool_name.clone().unwrap_or_default(),
                            "response": response,
                        },
                    }],
                }));
            }
            role => {
                let r = match role {
                    Role::User => "user",
                    _ => "model",
                };
                let content = if !pending_system.is_empty() {
                    let c = format!("{pending_system}\n{}", m.text_concat());
                    pending_system.clear();
                    c
                } else {
                    m.text_concat()
                };
                contents.push(serde_json::json!({ "role": r, "parts": [{ "text": content }] }));
            }
        }
    }
    let mut body = serde_json::json!({
        "contents": contents,
        "generationConfig": {
            "temperature": req.temperature,
            "maxOutputTokens": req.max_tokens,
        },
    });
    if !req.tools.is_empty() {
        let declarations: Vec<serde_json::Value> = req
            .tools
            .iter()
            .filter_map(|t| {
                let (name, description, parameters) = tool_function(t)?;
                Some(serde_json::json!({
                    "name": name,
                    "description": description,
                    "parameters": parameters,
                }))
            })
            .collect();
        body.as_object_mut().unwrap().insert(
            "tools".to_string(),
            serde_json::to_value(vec![serde_json::json!({
                "functionDeclarations": declarations,
            })])
            .unwrap_or_default(),
        );
    }
    body
}
