//! Persistent Luna session store.
//!
//! Saves and reloads Luna sessions atomically (temp file + rename) under
//! `~/.local/state/meow/luna_sessions/<session_id>.json` (the XDG state dir,
//! never inside the workspace `.meow/`). Persists session identity, messages,
//! control phase, plan graph, token usage / cost, and a decision log. Raw API
//! keys and secrets are never persisted.
//!
//! Pure `std` + `serde`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use crate::redaction::redact_secrets as redact_secrets_tool;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Directory under the XDG state dir where session files live.
fn sessions_dir() -> PathBuf {
    std::env::home_dir()
        .map(|h| h.join(".local/state/meow/luna_sessions"))
        .unwrap_or_else(|| std::env::temp_dir().join("meow-luna-sessions"))
}

/// A persistable Luna session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LunaSession {
    pub session_id: String,
    pub title: String,
    pub created_at: String, // ISO 8601 timestamp
    pub mode: String,       // "Controlled" or "DirectChat"
    pub messages: Vec<SerializableMessage>,
    pub control_phase: String,
    pub plan_graph: Option<SerializablePlanGraph>,
    pub token_usage: SerializableTokenUsage,
    pub decision_log: Vec<DecisionLogEntry>,
}

/// A serializable chat message (content-only; no images).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerializableMessage {
    pub role: String, // "system" / "user" / "assistant" / "tool"
    pub content: String,
}

/// A serializable plan node.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerializablePlanNode {
    pub id: String,
    pub title: String,
    pub allowed_paths: Vec<String>,
    pub depends_on: Vec<String>,
    pub status: String,
    pub verification_cmd: Option<String>,
}

/// A serializable plan graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerializablePlanGraph {
    pub goal: String,
    pub nodes: Vec<SerializablePlanNode>,
}

/// Token usage and estimated cost.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct SerializableTokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
    /// Estimated cost in USD cents.
    pub cost_cents: f64,
}

/// A record of a user decision during a session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DecisionLogEntry {
    /// A clarifying question was answered.
    QuestionAnswered { question_id: String, answer: String },
    /// A proposed diff was approved.
    DiffApproved { path: String },
    /// A proposed diff was rejected.
    DiffRejected { path: String, reason: String },
}

/// The session store: reads/writes `LunaSession` JSON files.
pub struct SessionStore {
    sessions_dir: PathBuf,
}

impl SessionStore {
    /// Open (creating if needed) the store at `~/.local/state/meow/luna_sessions`.
    pub fn open() -> std::io::Result<Self> {
        let sessions_dir = sessions_dir();
        fs::create_dir_all(&sessions_dir)?;
        Ok(Self { sessions_dir })
    }

    /// Open the store at an explicit directory (used by tests so they do not
    /// touch the real XDG state dir).
    pub fn with_dir(sessions_dir: PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(&sessions_dir)?;
        Ok(Self { sessions_dir })
    }

    /// Path for a given session id. Rejects empty ids or ids containing
    /// path separators, `..`, or NUL bytes to block path traversal.
    pub(crate) fn session_path(&self, session_id: &str) -> std::io::Result<PathBuf> {
        if session_id.is_empty()
            || session_id.contains('/')
            || session_id.contains('\\')
            || session_id.contains("..")
            || session_id.contains('\0')
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("invalid session id: {session_id:?}"),
            ));
        }
        Ok(self.sessions_dir.join(format!("{session_id}.json")))
    }

    /// List all saved session ids (newest first by mtime).
    pub fn list_sessions(&self) -> std::io::Result<Vec<String>> {
        let mut entries: Vec<(PathBuf, std::fs::FileType)> = Vec::new();
        for entry in fs::read_dir(&self.sessions_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                let ft = entry.file_type()?;
                entries.push((path, ft));
            }
        }
        entries.sort_by(|a, b| {
            let ma =
                a.0.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            let mb =
                b.0.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            mb.cmp(&ma) // newest first
        });
        Ok(entries
            .into_iter()
            .filter_map(|(p, _)| {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string())
            })
            .collect())
    }

    /// Save a session atomically (temp file + rename). Sanitizes all message
    /// content through `redact_secrets` so pasted secrets never persist on
    /// disk. The file is written with `0600` Unix permissions.
    pub fn save(&self, session: &LunaSession) -> std::io::Result<()> {
        let path = self.session_path(&session.session_id)?;
        // Deep-clone and redact all secret-bearing fields before serialization.
        let mut sanitized = session.clone();
        // Redact title.
        let (clean, _) = redact_secrets_tool(&sanitized.title);
        sanitized.title = clean;
        // Redact all message content.
        for msg in &mut sanitized.messages {
            let (clean, _) = redact_secrets_tool(&msg.content);
            msg.content = clean;
        }
        // Redact plan graph (goal + node titles + verification commands).
        if let Some(ref mut pg) = sanitized.plan_graph {
            let (clean, _) = redact_secrets_tool(&pg.goal);
            pg.goal = clean;
            for node in &mut pg.nodes {
                let (clean, _) = redact_secrets_tool(&node.title);
                node.title = clean;
                if let Some(ref mut cmd) = node.verification_cmd {
                    let (clean, _) = redact_secrets_tool(cmd);
                    *cmd = clean;
                }
            }
        }
        // Redact decision log entries (question answers, diff reasons).
        for entry in &mut sanitized.decision_log {
            match entry {
                DecisionLogEntry::QuestionAnswered { answer, .. } => {
                    let (clean, _) = redact_secrets_tool(answer);
                    *answer = clean;
                }
                DecisionLogEntry::DiffRejected { reason, .. } => {
                    let (clean, _) = redact_secrets_tool(reason);
                    *reason = clean;
                }
                DecisionLogEntry::DiffApproved { .. } => {}
            }
        }
        let json = serde_json::to_string_pretty(&sanitized)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let temp = path.with_extension("json.tmp");
        fs::write(&temp, json)?;
        fs::rename(&temp, &path)?;
        // Restrict to owner read/write only (0600).
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }

    /// Export a session as clean corporate Markdown: provider/model header,
    /// timestamps, redacted message bodies, and a safety note.
    pub fn export_markdown(session: &LunaSession) -> String {
        let mut out = String::new();
        out.push_str("# Luna Session Export\n\n");
        out.push_str(&format!("- **Session ID:** {}\n", session.session_id));
        out.push_str(&format!("- **Created:** {}\n", session.created_at));
        out.push_str(&format!("- **Mode:** {}\n", session.mode));
        out.push_str(&format!("- **Messages:** {}\n", session.messages.len()));
        out.push_str(&format!(
            "- **Tokens:** {} prompt / {} completion / {} total\n\n",
            session.token_usage.prompt_tokens,
            session.token_usage.completion_tokens,
            session.token_usage.total_tokens
        ));
        out.push_str("---\n\n");
        for msg in &session.messages {
            let role_label = match msg.role.as_str() {
                "system" => "System",
                "user" => "User",
                "assistant" => "Assistant",
                _ => "Tool",
            };
            let (clean, _) = redact_secrets_tool(&msg.content);
            out.push_str(&format!("## {role_label}\n\n"));
            out.push_str(&clean);
            out.push_str("\n\n");
        }
        out.push_str("---\n\n");
        out.push_str(
            "> Note: All persisted transcripts are redacted to remove potential secrets \
             (API keys, tokens, passwords) before being written to disk.\n",
        );
        out
    }

    /// Load a session by id. Returns `None` if not found.
    pub fn load(&self, session_id: &str) -> std::io::Result<Option<LunaSession>> {
        let path = self.session_path(session_id)?;
        if !path.exists() {
            return Ok(None);
        }
        let json = fs::read_to_string(&path)?;
        let session: LunaSession = serde_json::from_str(&json)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
        Ok(Some(session))
    }

    /// Delete a saved session by id.
    pub fn delete(&self, session_id: &str) -> std::io::Result<bool> {
        let path = self.session_path(session_id)?;
        if path.exists() {
            fs::remove_file(&path)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}
