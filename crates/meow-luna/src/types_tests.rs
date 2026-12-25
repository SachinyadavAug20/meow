    }

    #[test]
    fn message_text_concat_excludes_thinking() {
        let m = ChatMessage {
            role: Role::Assistant,
            parts: vec![
                ContentPart::Thinking("I should think first".into()),
                ContentPart::Text("visible answer".into()),
                ContentPart::Thinking("more thinking".into()),
            ],
        };
        assert_eq!(m.text_concat(), "visible answer");
        assert_eq!(m.thinking_concat(), "I should think first\nmore thinking");
        assert!(m.has_thinking());
    }

    #[test]
    fn message_push_thinking_appends_to_last_thinking_part() {
        let mut m = ChatMessage::text(Role::Assistant, "visible");
        m.push_thinking("think part one");
        m.push_thinking("think part two");
        assert_eq!(m.text_concat(), "visible");
        assert_eq!(m.thinking_concat(), "think part onethink part two");
        assert!(m.has_thinking());
    }
}
