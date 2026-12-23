//! Persistent Luna session store.
//!
//! Saves and reloads Luna sessions atomically (temp file + rename) under
//! `.meow/sessions/<session_id>.json`. Persists session identity, messages,
//! control phase, plan graph, token usage / cost, and a decision log. Raw API
//! keys and secrets are never persisted.
//!
//! Pure `std` + `serde`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use crate::redaction::redact_secrets as redact_secrets_tool;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Directory (relative to the workspace root) where session files live.
const SESSIONS_DIR: &str = ".meow/sessions";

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
    /// Open (creating if needed) the store at `<root>/.meow/sessions`.
    pub fn open(root: &Path) -> std::io::Result<Self> {
        let sessions_dir = root.join(SESSIONS_DIR);
        fs::create_dir_all(&sessions_dir)?;
        Ok(Self { sessions_dir })
    }

    /// Path for a given session id.
    fn session_path(&self, session_id: &str) -> PathBuf {
        self.sessions_dir.join(format!("{session_id}.json"))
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

    /// Save a session atomically (temp file + rename). Returns the session id.
    /// Sanitizes all message content through `redact_secrets` so pasted secrets
    /// never persist on disk in `.meow/sessions/<id>.json`.
    pub fn save(&self, session: &LunaSession) -> std::io::Result<()> {
        let path = self.session_path(&session.session_id);
        // Deep-clone and redact all message content before serialization.
        let mut sanitized = session.clone();
        for msg in &mut sanitized.messages {
            let (clean, _) = redact_secrets_tool(&msg.content);
            msg.content = clean;
        }
        let json = serde_json::to_string_pretty(&sanitized)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let temp = path.with_extension("json.tmp");
        fs::write(&temp, json)?;
        fs::rename(&temp, &path)?;
        Ok(())
    }

    /// Load a session by id. Returns `None` if not found.
    pub fn load(&self, session_id: &str) -> std::io::Result<Option<LunaSession>> {
        let path = self.session_path(session_id);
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
        let path = self.session_path(session_id);
        if path.exists() {
            fs::remove_file(&path)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    fn test_session() -> LunaSession {
        LunaSession {
            session_id: "test-001".to_string(),
            title: "Test session".to_string(),
            created_at: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs()
                .to_string(),
            mode: "Controlled".to_string(),
            messages: vec![SerializableMessage {
                role: "user".to_string(),
                content: "hello".to_string(),
            }],
            control_phase: "Idle".to_string(),
            plan_graph: None,
            token_usage: SerializableTokenUsage::default(),
            decision_log: vec![DecisionLogEntry::DiffApproved {
                path: "src/main.rs".to_string(),
            }],
        }
    }

    #[test]
    fn save_load_roundtrip() {
        let dir = tempfile_dir();
        let store = SessionStore::open(&dir).unwrap();
        let session = test_session();
        store.save(&session).unwrap();
        let loaded = store.load("test-001").unwrap().unwrap();
        assert_eq!(loaded.session_id, "test-001");
        assert_eq!(loaded.title, "Test session");
        assert_eq!(loaded.messages.len(), 1);
        assert_eq!(loaded.decision_log.len(), 1);
    }

    #[test]
    fn list_sessions_newest_first() {
        let dir = tempfile_dir();
        let store = SessionStore::open(&dir).unwrap();
        let mut s1 = test_session();
        s1.session_id = "s1".to_string();
        let mut s2 = test_session();
        s2.session_id = "s2".to_string();
        store.save(&s1).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));
        store.save(&s2).unwrap();
        let ids = store.list_sessions().unwrap();
        assert_eq!(ids, vec!["s2", "s1"]);
    }

    #[test]
    fn delete_session() {
        let dir = tempfile_dir();
        let store = SessionStore::open(&dir).unwrap();
        let session = test_session();
        store.save(&session).unwrap();
        assert!(store.delete("test-001").unwrap());
        assert!(store.load("test-001").unwrap().is_none());
        assert!(!store.delete("test-001").unwrap());
    }

    #[test]
    fn load_missing_session_returns_none() {
        let dir = tempfile_dir();
        let store = SessionStore::open(&dir).unwrap();
        assert!(store.load("nonexistent").unwrap().is_none());
    }

    fn tempfile_dir() -> PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("meow-session-test-{}-{}", std::process::id(), n));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }
}
