//! Tests for the live multi-turn tool-calling loop and session store.
//!
//! Uses a stub LLM provider (no network) to verify:
//! - Multi-turn loop: read_file -> propose_file_edit -> blocks until approved
//! - Session persistence: save/load roundtrip via SessionStore

use meow_luna::loop_runner::{AgentLoopRunner, DiffResponse, LoopEvent};
use meow_luna::provider::LlmProvider;
use meow_luna::session_store::{SerializableTokenUsage, SessionStore};
use meow_luna::tools::PendingDiff;
use meow_luna::types::CancelToken;
use meow_luna::types::{ChatRequest, StreamChunk, ToolCall};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// Stub provider that emits a read_file delta then a propose_file_edit tool call, then Done.
struct StubEditProvider {
    events: Vec<StreamChunk>,
}

/// Unique temp dir per call so parallel tests in the same binary don't collide
/// on the same workspace root (e.g. the shared `hello.txt`).
fn temp_dir() -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("meow-loop-test-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

impl LlmProvider for StubEditProvider {
    fn name(&self) -> &'static str {
        "stub-edit"
    }

    fn stream_chat(
        &self,
        _req: ChatRequest,
        tx: mpsc::Sender<StreamChunk>,
        _cancel: CancelToken,
    ) -> Result<(), meow_luna::error::LunaError> {
        for e in &self.events {
            let _ = tx.send(e.clone());
        }
        let _ = tx.send(StreamChunk::Done);
        Ok(())
    }
}

#[test]
fn tool_loop_blocks_until_approved() {
    let dir = temp_dir();
    // Create a file to read
    std::fs::write(dir.join("hello.txt"), "old content\n").unwrap();

    let events = vec![
        StreamChunk::Delta("I will read the file.\n".into()),
        StreamChunk::ToolCallDelta(ToolCall {
            id: "call_1".into(),
            name: "read_file".into(),
            arguments: r#"{"path": "hello.txt"}"#.into(),
        }),
        StreamChunk::Delta("Now I propose an edit.\n".into()),
        StreamChunk::ToolCallDelta(ToolCall {
            id: "call_2".into(),
            name: "propose_file_edit".into(),
            arguments: r#"{"path": "hello.txt", "new_content": "new content\n"}"#.into(),
        }),
        StreamChunk::Done,
    ];

    let runner = AgentLoopRunner::with_root(dir.clone()).unwrap();
    let (events_tx, events_rx) = mpsc::channel::<LoopEvent>();

    let handle = runner.spawn(
        Box::new(StubEditProvider { events }),
        meow_luna::types::ChatSession::new("stub", "stub-model"),
        Box::new(move |e| {
            let _ = events_tx.send(e);
        }),
        Arc::new(|| {}),
    );

    // Drain events until we get DiffProposed
    let mut diff: Option<PendingDiff> = None;
    for _ in 0..100 {
        if let Ok(e) = events_rx.recv_timeout(Duration::from_millis(50)) {
            if let LoopEvent::DiffProposed(d) = e {
                diff = Some(d);
                break;
            }
        } else {
            break;
        }
    }
    let diff = diff.expect("should receive DiffProposed");
    assert_eq!(diff.path.file_name().unwrap(), "hello.txt");
    assert!(diff.diff.contains("-old content"));
    assert!(diff.diff.contains("+new content"));

    // File should NOT be written yet
    let content = std::fs::read_to_string(dir.join("hello.txt")).unwrap();
    assert_eq!(content, "old content\n");

    // Approve the diff through the real LoopHandle response channel.
    handle.respond(DiffResponse::Accept);

    // Wait for the loop to finish
    let result = handle.join();
    assert!(!result.cancelled);
    assert!(result.turns_used >= 2);

    // File should now be written
    let content = std::fs::read_to_string(dir.join("hello.txt")).unwrap();
    assert_eq!(content, "new content\n");
}

#[test]
fn tool_loop_rejects_diff() {
    let dir = temp_dir();
    std::fs::write(dir.join("hello.txt"), "old content\n").unwrap();

    let events = vec![
        StreamChunk::ToolCallDelta(ToolCall {
            id: "call_1".into(),
            name: "propose_file_edit".into(),
            arguments: r#"{"path": "hello.txt", "new_content": "bad content\n"}"#.into(),
        }),
        StreamChunk::Done,
    ];

    let runner = AgentLoopRunner::with_root(dir.clone()).unwrap();
    let (events_tx, events_rx) = mpsc::channel::<LoopEvent>();

    let handle = runner.spawn(
        Box::new(StubEditProvider { events }),
        meow_luna::types::ChatSession::new("stub", "stub-model"),
        Box::new(move |e| {
            let _ = events_tx.send(e);
        }),
        Arc::new(|| {}),
    );

    // Receive DiffProposed
    let mut diff: Option<PendingDiff> = None;
    for _ in 0..100 {
        if let Ok(e) = events_rx.recv_timeout(Duration::from_millis(50)) {
            if let LoopEvent::DiffProposed(d) = e {
                diff = Some(d);
                break;
            }
        } else {
            break;
        }
    }
    let _diff = diff.expect("should receive DiffProposed");

    // Reject the diff through the real LoopHandle response channel.
    handle.respond(DiffResponse::Reject("not aligned".into()));

    // Give the thread time to process
    thread::sleep(Duration::from_millis(200));

    // File should NOT be written
    let content = std::fs::read_to_string(dir.join("hello.txt")).unwrap();
    assert_eq!(content, "old content\n");
}

#[test]
fn session_store_roundtrip() {
    let dir = temp_dir();
    let store = SessionStore::with_dir(dir.clone()).unwrap();

    let session = meow_luna::session_store::LunaSession {
        session_id: "sess-001".into(),
        title: "Test Session".into(),
        created_at: "2026-12-22T00:00:00Z".into(),
        mode: "Controlled".into(),
        messages: vec![meow_luna::session_store::SerializableMessage {
            role: "user".into(),
            content: "hello".into(),
        }],
        control_phase: "Idle".into(),
        plan_graph: None,
        token_usage: SerializableTokenUsage {
            prompt_tokens: 10,
            completion_tokens: 20,
            total_tokens: 30,
            cost_cents: 0.05,
        },
        decision_log: vec![meow_luna::session_store::DecisionLogEntry::DiffApproved {
            path: "src/main.rs".into(),
        }],
    };

    store.save(&session).unwrap();
    let loaded = store.load("sess-001").unwrap().unwrap();
    assert_eq!(loaded.session_id, "sess-001");
    assert_eq!(loaded.title, "Test Session");
    assert_eq!(loaded.messages.len(), 1);
    assert_eq!(loaded.token_usage.total_tokens, 30);
    assert_eq!(loaded.decision_log.len(), 1);

    // List sessions
    let ids = store.list_sessions().unwrap();
    assert_eq!(ids, vec!["sess-001"]);

    // Delete
    assert!(store.delete("sess-001").unwrap());
    assert!(store.load("sess-001").unwrap().is_none());
}
