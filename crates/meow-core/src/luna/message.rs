//! Chat session data model: messages, roles, and attached context pills.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU32, Ordering};

/// Role of a message in a chat session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageRole {
    System,
    User,
    Assistant,
}

impl MessageRole {
    pub fn label(self) -> &'static str {
        match self {
            MessageRole::System => "system",
            MessageRole::User => "user",
            MessageRole::Assistant => "luna",
        }
    }
}

/// A single chat message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
}

impl Message {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::User,
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Assistant,
            content: content.into(),
        }
    }
}

/// One turn of a chat: user message + assistant response (streaming or complete).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatSession {
    pub id: String,
    pub provider: super::config::LlmProvider,
    pub model: String,
    pub messages: Vec<Message>,
}

impl ChatSession {
    pub fn new(provider: super::config::LlmProvider, model: impl Into<String>) -> Self {
        Self {
            id: next_session_id(),
            provider,
            model: model.into(),
            messages: Vec::new(),
        }
    }

    /// Number of assistant messages (completed turns).
    pub fn turn_count(&self) -> usize {
        self.messages
            .iter()
            .filter(|m| m.role == MessageRole::Assistant)
            .count()
    }
}

/// What a context pill references: a whole file, a selection, diagnostics, or
/// an enclosing symbol (Luna `+Sym`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ContextPillKind {
    #[default]
    File,
    Sel,
    Diag,
    /// An enclosing symbol resolved at the cursor (`+Sym` pill). The symbol's
    /// name is stored in [`ContextPill::path`] and its line range in
    /// [`ContextPill::line_range`].
    Sym,
}

/// A file referenced in the chat, shown as a removable pill above the composer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextPill {
    pub path: String,
    /// Optional line range `start..=end` attached to the pill.
    pub line_range: Option<(usize, usize)>,
    /// What the pill references: the whole file, a selection, or diagnostics.
    pub kind: ContextPillKind,
}

impl ContextPill {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            line_range: None,
            kind: ContextPillKind::File,
        }
    }

    pub fn label(&self) -> String {
        match self.kind {
            ContextPillKind::Sym => match self.line_range {
                Some((start, end)) => format!("Sym: {} (L{}-L{})", self.path, start + 1, end + 1),
                None => format!("Sym: {}", self.path),
            },
            _ => match self.line_range {
                Some((start, end)) => format!("{}#{}–{}", self.path, start, end),
                None => self.path.clone(),
            },
        }
    }
}

/// Monotonic session-id counter (lightweight, no `uuid` dependency).
static SESSION_ID_COUNTER: AtomicU32 = AtomicU32::new(0);

fn next_session_id() -> String {
    let n = SESSION_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("luna-{n:06x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::luna::LlmProvider;

    #[test]
    fn chat_session_turn_counts_assistant_messages_only() {
        let mut session = ChatSession::new(LlmProvider::OpenAI, "gpt-4o-mini");
        session.messages.push(Message::user("hi"));
        session.messages.push(Message::assistant("hello"));
        session.messages.push(Message::user("again"));
        assert_eq!(session.turn_count(), 1);
    }

    #[test]
    fn session_ids_are_unique() {
        let a = ChatSession::new(LlmProvider::OpenAI, "m");
        let b = ChatSession::new(LlmProvider::OpenAI, "m");
        assert_ne!(a.id, b.id);
    }

    #[test]
    fn context_pill_label_includes_line_range_when_present() {
        let pill = ContextPill::new("src/main.rs");
        assert_eq!(pill.label(), "src/main.rs");
        let pill = ContextPill {
            path: "src/main.rs".into(),
            line_range: Some((10, 20)),
            kind: ContextPillKind::File,
        };
        assert_eq!(pill.label(), "src/main.rs#10–20");
    }
}
