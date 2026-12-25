//! Core chat types shared between `meow-luna` providers and consumers.
//!
//! Pure data: zero GUI, zero async. Serde is used only at provider wire
//! boundaries; these types themselves don't derive Serialize/Deserialize so
//! the crate stays protocol-agnostic.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Role of a message in a chat session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::System => "system",
            Role::User => "user",
            Role::Assistant => "assistant",
            Role::Tool => "tool",
        }
    }
}

/// A single content part of a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentPart {
    Text(String),
    Thinking(String),
    ImageBase64 { mime: String, data: String },
}

/// A single chat message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: Role,
    pub parts: Vec<ContentPart>,
    /// Native tool calls requested by this assistant message (OpenAI-compatible
    /// `tool_calls` / Anthropic `tool_use` / Gemini `functionCall`).
    pub tool_calls: Vec<ToolCall>,
    /// For `Role::Tool` messages: the id of the assistant tool call this result
    /// answers, so providers can serialize native `tool`/`tool_result` messages
    /// instead of falling back to a user-prefixed `[Tool Result]`.
    pub tool_call_id: Option<String>,
    /// For `Role::Tool` messages: the name of the tool that produced this
    /// result (Gemini `functionResponse.name`).
    pub tool_name: Option<String>,
}

impl ChatMessage {
    pub fn text(role: Role, text: impl Into<String>) -> Self {
        Self {
            role,
            parts: vec![ContentPart::Text(text.into())],
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
        }
    }

    /// Assistant message that carries native tool calls (no text parts).
    pub fn tool_call(role: Role, tool_calls: Vec<ToolCall>) -> Self {
        debug_assert_eq!(
            role,
            Role::Assistant,
            "tool_call messages must be assistant"
        );
        Self {
            role,
            parts: Vec::new(),
            tool_calls,
            tool_call_id: None,
            tool_name: None,
        }
    }

    /// Tool result message answering a previous assistant tool call.
    pub fn tool_result(
        tool_call_id: impl Into<String>,
        tool_name: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            role: Role::Tool,
            parts: vec![ContentPart::Text(text.into())],
            tool_calls: Vec::new(),
            tool_call_id: Some(tool_call_id.into()),
            tool_name: Some(tool_name.into()),
        }
    }

    /// Concatenate all text parts into a single string (newline separated).
    ///
    /// Thinking parts are deliberately excluded so reasoning tokens are never
    /// sent back in follow-up prompts or merged into the visible reply body.
    pub fn text_concat(&self) -> String {
        self.parts
            .iter()
            .filter_map(|p| match p {
                ContentPart::Text(t) => Some(t.as_str()),
                ContentPart::Thinking(_) | ContentPart::ImageBase64 { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Concatenate all thinking parts into a single string (newline separated).
    pub fn thinking_concat(&self) -> String {
        self.parts
            .iter()
            .filter_map(|p| match p {
                ContentPart::Thinking(t) => Some(t.as_str()),
                ContentPart::Text(_) | ContentPart::ImageBase64 { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Returns `true` if the message has any non-empty thinking content.
    pub fn has_thinking(&self) -> bool {
        self.parts
            .iter()
            .any(|p| matches!(p, ContentPart::Thinking(t) if !t.is_empty()))
    }

    /// Append `text` to the last text part, creating one if absent.
    pub fn push_text(&mut self, text: &str) {
        match self.parts.last_mut() {
            Some(ContentPart::Text(t)) => t.push_str(text),
            _ => self.parts.push(ContentPart::Text(text.to_string())),
        }
    }

    /// Append `text` to the last thinking part, creating one if absent.
    pub fn push_thinking(&mut self, text: &str) {
        match self.parts.last_mut() {
            Some(ContentPart::Thinking(t)) => t.push_str(text),
            _ => self.parts.push(ContentPart::Thinking(text.to_string())),
        }
    }
}

/// A tool call emitted by the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// Token usage counters for a completed request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TokenUsage {
    pub prompt: u32,
    pub completion: u32,
    pub total: u32,
}

/// A streaming chunk emitted by a provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamChunk {
    /// Incremental text delta.
    Delta(String),
    /// Incremental reasoning/thinking delta (never sent back in follow-up prompts).
    ThinkingDelta(String),
    /// Incremental tool-call delta.
    ToolCallDelta(ToolCall),
    /// Final token usage.
    Usage(TokenUsage),
    /// Stream completed normally.
    Done,
    /// Stream terminated with an error.
    Error(String),
}

/// A cancellation token shared between the caller and the streaming thread.
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    inner: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Set the cancellation flag; streaming should abort on the next check.
    pub fn cancel(&self) {
        self.inner.store(true, Ordering::SeqCst);
    }

    /// Return `true` if cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.inner.load(Ordering::Relaxed)
    }
}

/// A complete chat request handed to a provider.
#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    /// Native OpenAI-compatible tool schemas. When non-empty, providers should
    /// emit `choices[0].delta.tool_calls` SSE fragments instead of relying on
    /// prompt-injected JSON lines. Defaults to an empty vector.
    pub tools: Vec<serde_json::Value>,
}

/// A chat session: provider/model plus the message history.
#[derive(Debug, Clone)]
pub struct ChatSession {
    pub id: String,
    pub provider: String,
    pub model: String,
    /// Wall-clock timestamp (seconds since epoch) when the session was created.
    pub created_at: String,
    pub messages: Vec<ChatMessage>,
}

impl ChatSession {
    pub fn new(provider: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            id: next_session_id(),
            provider: provider.into(),
            model: model.into(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs().to_string())
                .unwrap_or_default(),
            messages: Vec::new(),
        }
    }

    /// Number of assistant messages (completed turns).
    pub fn turn_count(&self) -> usize {
        self.messages
            .iter()
            .filter(|m| m.role == Role::Assistant)
            .count()
    }
}

/// Monotonic session-id counter (lightweight, no `uuid` dependency).
static SESSION_ID_COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn next_session_id() -> String {
    let n = SESSION_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("luna-{n:06x}")
}
