//! Session persistence for [`LunaEngine`](crate::luna::engine::LunaEngine).
//!
//! Reads/writes `.meow/sessions/<session_id>.json` via [`SessionStore`].
//! Raw API keys and secrets are never persisted.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::UNIX_EPOCH;

use meow_luna::control::ControlMachine;
use meow_luna::redact_secrets;
use meow_luna::session_store::{LunaSession, SerializableMessage, SerializableTokenUsage};
use meow_luna::types::{ChatMessage, ChatSession, ContentPart, Role, TokenUsage};

use crate::luna::engine::{LunaEngine, LunaMode};

/// Monotonic session-id counter (lightweight, no `uuid` dependency).
static SESSION_ID_COUNTER: AtomicU32 = AtomicU32::new(0);

/// Mint a session id from timestamp + counter.
fn next_session_id() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let n = SESSION_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("luna-{now:x}-{n:06x}")
}

impl LunaEngine {
    /// Save the current (non-empty) session to disk. Skips empty sessions and
    /// never persists raw API keys.
    pub fn save_current_session(&self) -> Result<(), String> {
        if self.session.messages.is_empty() {
            return Ok(());
        }
        let title = session_title(&self.session.messages);
        let messages: Vec<SerializableMessage> = self
            .session
            .messages
            .iter()
            .map(|m| SerializableMessage {
                role: m.role.as_str().to_string(),
                content: m.text_concat(),
            })
            .collect();
        let session = LunaSession {
            session_id: self.session_id.clone(),
            title,
            created_at: self.session.created_at.clone(),
            mode: mode_string(self.luna_mode),
            messages,
            control_phase: format!("{:?}", self.control.phase),
            plan_graph: None,
            token_usage: SerializableTokenUsage {
                prompt_tokens: self.usage.prompt,
                completion_tokens: self.usage.completion,
                total_tokens: self.usage.total,
                cost_cents: 0.0,
            },
            decision_log: Vec::new(),
        };
        self.session_store.save(&session).map_err(|e| e.to_string())
    }

    /// List saved sessions, newest first.
    pub fn list_saved_sessions(&self) -> Vec<LunaSession> {
        let mut out: Vec<LunaSession> = Vec::new();
        if let Ok(ids) = self.session_store.list_sessions() {
            for id in ids {
                if let Ok(Some(s)) = self.session_store.load(&id) {
                    out.push(s);
                }
            }
        }
        out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        out
    }

    /// Stop any active stream, then load a saved session by id, restoring
    /// messages, mode, and session id. Clears tool traces and pending diff.
    pub fn load_saved_session(&mut self, session_id: &str) -> Result<(), String> {
        self.stop_stream();
        let session = self
            .session_store
            .load(session_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("session {session_id} not found"))?;
        self.session_id = session.session_id.clone();
        self.session.id = session.session_id.clone();
        self.session.created_at = session.created_at.clone();
        self.session.messages = session
            .messages
            .into_iter()
            .map(|m| ChatMessage {
                role: match m.role.as_str() {
                    "system" => Role::System,
                    "user" => Role::User,
                    "assistant" => Role::Assistant,
                    _ => Role::Tool,
                },
                parts: vec![ContentPart::Text(m.content)],
                tool_calls: Vec::new(),
                tool_call_id: None,
                tool_name: None,
            })
            .collect();
        self.luna_mode = match session.mode.as_str() {
            "DirectChat" => LunaMode::DirectChat,
            _ => LunaMode::Controlled,
        };
        self.control = ControlMachine::new();
        self.tool_traces.clear();
        self.pending_diff = None;
        self.modified_files.clear();
        self.error = None;
        self.usage = TokenUsage::default();
        Ok(())
    }

    /// Delete a saved session by id.
    pub fn delete_saved_session(&self, session_id: &str) -> Result<(), String> {
        self.session_store
            .delete(session_id)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Export the current session as clean Markdown: role headings + body,
    /// stripping raw internal context wrappers.
    pub fn export_session_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str("# Luna Session Export\n\n");
        out.push_str(&format!("- **Session ID:** {}\n", self.session_id));
        out.push_str(&format!(
            "- **Provider/Model:** {}/{}\n",
            self.session.provider, self.session.model
        ));
        out.push_str(&format!(
            "- **Messages:** {}\n",
            self.session.messages.len()
        ));
        out.push_str(&format!(
            "- **Total Tokens:** {}\n\n",
            self.effective_total_tokens()
        ));
        out.push_str("---\n\n");
        for msg in &self.session.messages {
            let role_label = match msg.role {
                Role::System => "System",
                Role::User => "User",
                Role::Assistant => "Assistant",
                Role::Tool => "Tool",
            };
            out.push_str(&format!("## {}\n\n", role_label));
            let (redacted, _) = redact_secrets(&msg.text_concat());
            out.push_str(&redacted);
            out.push_str("\n\n---\n\n");
        }
        out
    }

    /// Save the current non-empty session, stop any stream, clear messages,
    /// traces, pending diff, and error, reset the control machine, and mint a
    /// fresh session id.
    pub fn start_new_session(&mut self) {
        let _ = self.save_current_session();
        self.stop_stream();
        self.session.messages.clear();
        self.tool_traces.clear();
        self.pending_diff = None;
        self.modified_files.clear();
        self.error = None;
        self.usage = TokenUsage::default();
        self.control = ControlMachine::new();
        self.session_id = next_session_id();
        if let Some(profile) = self.config.profile().cloned() {
            self.session = ChatSession::new(profile.kind.label(), profile.model.clone());
        }
    }
}

/// First user message truncated to 48 chars, falling back to "Luna session".
fn session_title(messages: &[ChatMessage]) -> String {
    let first_user = messages.iter().find(|m| m.role == Role::User);
    if let Some(m) = first_user {
        let text = m.text_concat();
        let line = text.lines().next().unwrap_or("");
        let trimmed = line.trim();
        if trimmed.len() > 48 {
            return char_truncate(trimmed, 40).to_string() + "\u{2026}";
        }
        return trimmed.to_string();
    }
    "Luna session".to_string()
}

fn mode_string(mode: LunaMode) -> String {
    match mode {
        LunaMode::Controlled => "Controlled".to_string(),
        LunaMode::DirectChat => "DirectChat".to_string(),
    }
}

/// Truncate `s` to at most `max_chars` Unicode characters on a char boundary.
fn char_truncate(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_title_truncates_long_user_message() {
        let long = "a".repeat(200);
        let messages = vec![ChatMessage {
            role: Role::User,
            parts: vec![ContentPart::Text(long.clone())],
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
        }];
        let title = session_title(&messages);
        assert!(title.len() <= 48);
        assert!(title.ends_with("\u{2026}"));
    }

    #[test]
    fn session_title_falls_back_when_no_user_message() {
        let messages = vec![ChatMessage {
            role: Role::Assistant,
            parts: vec![ContentPart::Text("hi".into())],
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
        }];
        assert_eq!(session_title(&messages), "Luna session");
    }
}
