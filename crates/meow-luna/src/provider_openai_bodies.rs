//! OpenAI-compatible request body.

use crate::types::{ChatRequest, ContentPart, Role};

/// Build an OpenAI-compatible request body.
///
/// When a message carries `ContentPart::ImageBase64` parts (screenshots /
/// media captures attached via Prompt Proxy or Media Capture), `content` is
/// serialized as a multimodal array of OpenAI-compatible parts so
/// `nvidia/nemotron-3.5-super-vl-120b-a12b` (and other NIM models) receive the
/// images natively:
/// `{ "type": "image_url", "image_url": { "url": "data:<mime>;base64,<data>" } }`.
///
/// Native multi-turn tool calls:
/// * Assistant messages carrying `tool_calls` serialize native
///   `"tool_calls": [{ "id", "type": "function", "function": {...} }]`.
/// * `Role::Tool` messages with a `tool_call_id` serialize native
///   `{ "role": "tool", "tool_call_id", "content" }` so OpenAI-compatible
///   endpoints accept them without `tool_call_id required` errors.
/// * `Role::Tool` messages without a `tool_call_id` fall back to a user-prefixed
///   `[Tool Result]: ...` message for backwards compatibility with old saved
///   sessions.
pub(crate) fn openai_body(req: &ChatRequest) -> serde_json::Value {
    let mut seen_tool_call_ids: std::collections::HashSet<String> =
        std::collections::HashSet::new();
    let messages: Vec<serde_json::Value> = req
        .messages
        .iter()
        .map(|m| {
            match m.role {
                Role::Assistant if !m.tool_calls.is_empty() => {
                    for call in &m.tool_calls {
                        seen_tool_call_ids.insert(call.id.clone());
                    }
                    let tool_calls: Vec<serde_json::Value> = m
                        .tool_calls
                        .iter()
                        .map(|call| {
                            serde_json::json!({
                                "id": call.id,
                                "type": "function",
                                "function": {
                                    "name": call.name,
                                    "arguments": call.arguments,
                                },
                            })
                        })
                        .collect();
                    serde_json::json!({
                        "role": "assistant",
                        "content": m.text_concat(),
                        "tool_calls": tool_calls,
                    })
                }
                Role::Tool if m.tool_call_id.is_some() => serde_json::json!({
                    "role": "tool",
                    "tool_call_id": m.tool_call_id,
                    "content": m.text_concat(),
                }),
                Role::Tool => serde_json::json!({
                    "role": "user",
                    "content": format!("[Tool Result]: {}", m.text_concat()),
                }),
                role => {
                    let content = if m
                        .parts
                        .iter()
                        .any(|p| matches!(p, ContentPart::ImageBase64 { .. }))
                    {
                        serde_json::json!(m.parts.iter().map(|p| match p {
                            ContentPart::Text(t) => {
                                serde_json::json!({ "type": "text", "text": t })
                            }
                            ContentPart::Thinking(t) => {
                                serde_json::json!({ "type": "text", "text": t })
                            }
                            ContentPart::ImageBase64 { mime, data } => {
                                serde_json::json!({
                                    "type": "image_url",
                                    "image_url": { "url": format!("data:{};base64,{}", mime, data) },
                                })
                            }
                        }).collect::<Vec<_>>())
                    } else {
                        serde_json::json!(m.text_concat())
                    };
                    serde_json::json!({ "role": role.as_str(), "content": content })
                }
            }
        })
        .collect();
    let _ = seen_tool_call_ids;

    let mut body = serde_json::json!({
        "model": req.model,
        "messages": messages,
        "stream": true,
        "temperature": req.temperature,
        "max_tokens": req.max_tokens,
    });

    // Attach native tool schemas so OpenAI-compatible endpoints (NVIDIA NIM,
    // OpenAI, Ollama) emit `choices[0].delta.tool_calls` SSE fragments.
    if !req.tools.is_empty() {
        body.as_object_mut().unwrap().insert(
            "tools".to_string(),
            serde_json::to_value(&req.tools).unwrap_or_default(),
        );
        body.as_object_mut()
            .unwrap()
            .insert("tool_choice".to_string(), serde_json::json!("auto"));
    }

    body
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ChatMessage;

    #[test]
    fn openai_body_serializes_image_base64_as_multimodal_image_url() {
        let req = ChatRequest {
            model: "nvidia/nemotron-3.5-super-vl-120b-a12b".into(),
            messages: vec![ChatMessage {
                role: Role::User,
                parts: vec![
                    ContentPart::Text("what is in this image?".into()),
                    ContentPart::ImageBase64 {
                        mime: "image/png".into(),
                        data: "iVBORw0KGgo".into(),
                    },
                ],
                tool_calls: Vec::new(),
                tool_call_id: None,
                tool_name: None,
            }],
            temperature: 0.2,
            max_tokens: 1024,
            tools: Vec::new(),
        };
        let body = openai_body(&req);
        let content = &body["messages"][0]["content"];
        assert!(content.is_array());
        let parts = content.as_array().unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0]["type"], "text");
        assert_eq!(parts[0]["text"], "what is in this image?");
        assert_eq!(parts[1]["type"], "image_url");
        assert_eq!(
            parts[1]["image_url"]["url"],
            "data:image/png;base64,iVBORw0KGgo"
        );
    }

    #[test]
    fn openai_body_text_only_stays_a_plain_string() {
        let req = ChatRequest {
            model: "m".into(),
            messages: vec![ChatMessage::text(Role::User, "hello")],
            temperature: 0.2,
            max_tokens: 1024,
            tools: Vec::new(),
        };
        let body = openai_body(&req);
        assert_eq!(body["messages"][0]["content"], "hello");
    }

    #[test]
    fn openai_body_includes_tools_and_tool_choice_when_non_empty() {
        let req = ChatRequest {
            model: "m".into(),
            messages: vec![ChatMessage::text(Role::User, "hi")],
            temperature: 0.2,
            max_tokens: 1024,
            tools: vec![serde_json::json!({
                "type": "function",
                "function": {"name": "read_file", "description": "read a file", "parameters": {}}
            })],
        };
        let body = openai_body(&req);
        assert_eq!(body["tool_choice"], "auto");
        let tools = body["tools"].as_array().expect("tools present");
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["type"], "function");
        assert_eq!(tools[0]["function"]["name"], "read_file");
    }

    #[test]
    fn openai_body_omits_tools_when_empty() {
        let req = ChatRequest {
            model: "m".into(),
            messages: vec![ChatMessage::text(Role::User, "hello")],
            temperature: 0.2,
            max_tokens: 1024,
            tools: Vec::new(),
        };
        let body = openai_body(&req);
        assert!(body.get("tools").is_none());
        assert!(body.get("tool_choice").is_none());
    }
}
