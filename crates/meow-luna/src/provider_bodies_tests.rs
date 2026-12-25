#[cfg(test)]
mod tests {
    use crate::provider_bodies::{anthropic_body, gemini_body};
    use crate::types::{ChatMessage, ChatRequest, ContentPart, Role};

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
                    tool_calls: Vec::new(),
                    tool_call_id: None,
                    tool_name: None,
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
