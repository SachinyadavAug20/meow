//! Shared OpenAI / Anthropic / Gemini request bodies.
//!
//! Extracted from [`crate::provider`] so that file stays under the LOC cap.

use crate::types::{ChatRequest, ContentPart, Role};

/// Build an OpenAI-compatible request body.
///
/// When a message carries `ContentPart::ImageBase64` parts (screenshots /
/// media captures attached via Prompt Proxy or Media Capture), `content` is
/// serialized as a multimodal array of OpenAI-compatible parts so
/// `nvidia/nemotron-3.5-super-vl-120b-a12b` (and other NIM models) receive the
/// images natively:
/// `{ "type": "image_url", "image_url": { "url": "data:<mime>;base64,<data>" } }`.
pub(crate) fn openai_body(req: &ChatRequest) -> serde_json::Value {
    let messages: Vec<serde_json::Value> =
        req.messages
            .iter()
            .map(|m| {
                let role = match m.role {
                    // NVIDIA NIM / OpenAI reject `"role": "tool"` unless the
                    // preceding assistant message carried native `tool_calls` with
                    // matching ids. Since we cannot guarantee that here, serialize
                    // tool results as user messages prefixed with [Tool Result] so
                    // OpenAI-compatible endpoints never return HTTP 400
                    // `tool_call_id required`.
                    Role::Tool => "user",
                    role => role.as_str(),
                };
                let content = if m.role == Role::Tool {
                    serde_json::json!(format!(
                        "[Tool Result — {}]: {}",
                        m.parts
                            .iter()
                            .filter_map(|p| match p {
                                ContentPart::Text(t) => Some(t.as_str()),
                                _ => None,
                            })
                            .collect::<Vec<_>>()
                            .join("\n"),
                        m.text_concat()
                    ))
                } else if m
                    .parts
                    .iter()
                    .any(|p| matches!(p, ContentPart::ImageBase64 { .. }))
                {
                    serde_json::json!(m.parts.iter().map(|p| match p {
                    ContentPart::Text(t) => serde_json::json!({ "type": "text", "text": t }),
                    ContentPart::ImageBase64 { mime, data } => serde_json::json!({
                        "type": "image_url",
                        "image_url": { "url": format!("data:{};base64,{}", mime, data) },
                    }),
                }).collect::<Vec<_>>())
                } else {
                    serde_json::json!(m.text_concat())
                };
                serde_json::json!({ "role": role, "content": content })
            })
            .collect();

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

/// Build an Anthropic messages request body.
pub(crate) fn anthropic_body(req: &ChatRequest) -> serde_json::Value {
    let mut system = String::new();
    let messages: Vec<serde_json::Value> = req
        .messages
        .iter()
        .filter_map(|m| match m.role {
            crate::types::Role::System => {
                system = m.text_concat();
                None
            }
            role => Some(serde_json::json!({
                "role": role.as_str(),
                "content": m.text_concat(),
            })),
        })
        .collect();
    serde_json::json!({
        "model": req.model,
        "max_tokens": req.max_tokens,
        "system": system,
        "messages": messages,
        "stream": true,
        "temperature": req.temperature,
    })
}

/// Build a Gemini streamGenerateContent request body.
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
    serde_json::json!({
        "contents": parts,
        "generationConfig": {
            "temperature": req.temperature,
            "maxOutputTokens": req.max_tokens,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ChatMessage, Role};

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
