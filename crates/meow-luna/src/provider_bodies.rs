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
/// `Role::Tool` messages serialize as `"role": "user"` with a
/// `[Tool Result]: ...` prefix so Anthropic never returns HTTP 400 over a
/// missing `tool_use_id`.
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
/// When `req.tools` is non-empty, OpenAI-compatible tool schemas are converted
/// into Gemini `tools: [{ "functionDeclarations": [{ "name", "description",
/// "parameters" }] }]` and attached so the model emits `functionCall` parts.
pub(crate) fn gemini_body(req: &ChatRequest) -> serde_json::Value {
    let mut parts: Vec<serde_json::Value> = Vec::new();
    let mut pending_system = String::new();
    for m in &req.messages {
        match m.role {
            crate::types::Role::System => {
                pending_system = m.text_concat();
            }
            role => {
                let r = match role {
                    crate::types::Role::User => "user",
                    _ => "model",
                };
                let content = if !pending_system.is_empty() {
                    let c = format!("{pending_system}\n{}", m.text_concat());
                    pending_system.clear();
                    c
                } else {
                    m.text_concat()
                };
                parts.push(serde_json::json!({ "role": r, "parts": [{ "text": content }] }));
            }
        }
    }
    let mut body = serde_json::json!({
        "contents": parts,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ChatMessage, ContentPart};

    #[test]
    fn anthropic_body_includes_tools_when_non_empty() {
        let req = ChatRequest {
            model: "claude-3-5-sonnet".into(),
            messages: vec![ChatMessage::text(Role::User, "hi")],
            temperature: 0.2,
            max_tokens: 1024,
            tools: vec![serde_json::json!({
                "type": "function",
                "function": {
                    "name": "read_file",
                    "description": "read a file",
                    "parameters": {"type": "object", "properties": {}}
                }
            })],
        };
        let body = anthropic_body(&req);
        let tools = body["tools"].as_array().expect("anthropic tools present");
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["name"], "read_file");
        assert_eq!(tools[0]["description"], "read a file");
        assert_eq!(tools[0]["input_schema"]["type"], "object");
    }

    #[test]
    fn anthropic_body_omits_tools_when_empty() {
        let req = ChatRequest {
            model: "claude-3-5-sonnet".into(),
            messages: vec![ChatMessage::text(Role::User, "hello")],
            temperature: 0.2,
            max_tokens: 1024,
            tools: Vec::new(),
        };
        let body = anthropic_body(&req);
        assert!(body.get("tools").is_none());
    }

    #[test]
    fn anthropic_body_serializes_tool_result_as_user_message() {
        let req = ChatRequest {
            model: "claude-3-5-sonnet".into(),
            messages: vec![
                ChatMessage::text(Role::Assistant, "calling"),
                ChatMessage {
                    role: Role::Tool,
                    parts: vec![ContentPart::Text("{\"ok\": true}".into())],
                },
            ],
            temperature: 0.2,
            max_tokens: 1024,
            tools: Vec::new(),
        };
        let body = anthropic_body(&req);
        assert_eq!(body["messages"][1]["role"], "user");
        assert!(
            body["messages"][1]["content"]
                .as_str()
                .unwrap()
                .contains("[Tool Result]:")
        );
    }

    #[test]
    fn gemini_body_includes_tools_when_non_empty() {
        let req = ChatRequest {
            model: "gemini-1.5-flash".into(),
            messages: vec![ChatMessage::text(Role::User, "hi")],
            temperature: 0.2,
            max_tokens: 1024,
            tools: vec![serde_json::json!({
                "type": "function",
                "function": {
                    "name": "read_file",
                    "description": "read a file",
                    "parameters": {"type": "object"}
                }
            })],
        };
        let body = gemini_body(&req);
        let decls = body["tools"][0]["functionDeclarations"]
            .as_array()
            .expect("gemini declarations present");
        assert_eq!(decls.len(), 1);
        assert_eq!(decls[0]["name"], "read_file");
        assert_eq!(decls[0]["description"], "read a file");
        assert_eq!(decls[0]["parameters"]["type"], "object");
    }

    #[test]
    fn gemini_body_omits_tools_when_empty() {
        let req = ChatRequest {
            model: "gemini-1.5-flash".into(),
            messages: vec![ChatMessage::text(Role::User, "hello")],
            temperature: 0.2,
            max_tokens: 1024,
            tools: Vec::new(),
        };
        let body = gemini_body(&req);
        assert!(body.get("tools").is_none());
    }
}
