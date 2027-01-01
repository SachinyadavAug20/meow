//! Integration tests for [`crate::session_store::SessionStore`].
//! Uses only the public API.

use meow_luna::session_store::{
    LunaSession, SerializableMessage, SerializableTokenUsage, SessionStore,
};
use std::fs;

fn sample_session() -> LunaSession {
    LunaSession {
        session_id: "test-1".to_string(),
        title: "Hello world".to_string(),
        created_at: "2027-01-01T00:00:00Z".to_string(),
        mode: "Controlled".to_string(),
        messages: vec![SerializableMessage {
            role: "user".to_string(),
            content: "sk-1234567890abcdefghijkl please help".to_string(),
        }],
        control_phase: "Idle".to_string(),
        plan_graph: None,
        token_usage: SerializableTokenUsage {
            prompt_tokens: 10,
            completion_tokens: 5,
            total_tokens: 15,
            cost_cents: 0.0,
        },
        decision_log: Vec::new(),
    }
}

#[test]
fn save_load_roundtrip_redacts_secrets() {
    let dir = std::env::temp_dir().join(format!("meow-ss-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let store = SessionStore::with_dir(dir.clone()).unwrap();
    let session = sample_session();
    store.save(&session).unwrap();
    // File is 0600 on unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = fs::metadata(dir.join("test-1.json")).unwrap();
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
    }
    let loaded = store.load("test-1").unwrap().unwrap();
    assert!(!loaded.messages[0].content.contains("sk-"));
    assert!(loaded.messages[0].content.contains("[REDACTED_SECRET]"));
    assert_eq!(loaded.title, "Hello world");
    let ids = store.list_sessions().unwrap();
    assert_eq!(ids, vec!["test-1"]);
    assert!(store.delete("test-1").unwrap());
    assert!(store.load("test-1").unwrap().is_none());
}

#[test]
fn export_markdown_contains_header_and_body() {
    let md = SessionStore::export_markdown(&sample_session());
    assert!(md.contains("# Luna Session Export"));
    assert!(md.contains("test-1"));
    assert!(md.contains("Controlled"));
    assert!(!md.contains("sk-"));
    assert!(md.contains("[REDACTED_SECRET]"));
    assert!(md.contains("redacted"));
}
