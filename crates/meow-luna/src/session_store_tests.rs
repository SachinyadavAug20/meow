//! Unit tests for [`crate::session_store::SessionStore`].
//! Extracted so `session_store.rs` stays under the 300 LOC cap.

use crate::session_store::*;
use std::fs;
use std::path::PathBuf;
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
    let store = SessionStore::with_dir(dir.clone()).unwrap();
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
    let store = SessionStore::with_dir(dir.clone()).unwrap();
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
    let store = SessionStore::with_dir(dir.clone()).unwrap();
    let session = test_session();
    store.save(&session).unwrap();
    assert!(store.delete("test-001").unwrap());
    assert!(store.load("test-001").unwrap().is_none());
    assert!(!store.delete("test-001").unwrap());
}

#[test]
fn load_missing_session_returns_none() {
    let dir = tempfile_dir();
    let store = SessionStore::with_dir(dir.clone()).unwrap();
    assert!(store.load("nonexistent").unwrap().is_none());
}

#[test]
fn session_path_rejects_traversal() {
    let dir = tempfile_dir();
    let store = SessionStore::with_dir(dir.clone()).unwrap();
    assert!(store.session_path("../../etc/passwd").is_err());
    assert!(store.session_path("a/b").is_err());
    assert!(store.session_path("").is_err());
    assert!(store.session_path("..").is_err());
    assert!(store.session_path("a\0b").is_err());
    assert!(store.session_path("session-001").is_ok());
}

#[test]
fn save_rejects_traversal_session_id() {
    let dir = tempfile_dir();
    let store = SessionStore::with_dir(dir.clone()).unwrap();
    let mut session = test_session();
    session.session_id = "../../etc/passwd".to_string();
    assert!(store.save(&session).is_err());
}

fn tempfile_dir() -> PathBuf {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("meow-session-test-{}-{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}
