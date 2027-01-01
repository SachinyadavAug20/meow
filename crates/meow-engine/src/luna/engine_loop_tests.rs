//! Tests for `engine_loop.rs`.

use crate::luna::engine::{LunaEngine, LunaMode};
use crate::luna::engine_provider::start_turn;
use meow_luna::error::LunaError;
use meow_luna::loop_runner::DiffResponse;
use meow_luna::provider::LlmProvider;
use meow_luna::session_store::SessionStore;
use meow_luna::tools::ToolExecutor;
use meow_luna::types::{CancelToken, ChatMessage, ChatRequest, Role, StreamChunk, ToolCall};
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// Mock LLM provider that returns scripted `StreamChunk`s.
/// On the first stream it emits a `read_file` then a `propose_file_edit`;
/// on subsequent streams it emits just `Done` so the loop reaches
/// completion.
struct MockProvider {
    first: std::sync::atomic::AtomicBool,
}

impl MockProvider {
    fn new() -> Self {
        Self {
            first: std::sync::atomic::AtomicBool::new(true),
        }
    }
}

impl LlmProvider for MockProvider {
    fn name(&self) -> &'static str {
        "mock"
    }

    fn stream_chat(
        &self,
        _req: ChatRequest,
        tx: mpsc::Sender<StreamChunk>,
        _cancel: CancelToken,
    ) -> Result<(), LunaError> {
        if self.first.swap(false, std::sync::atomic::Ordering::Relaxed) {
            let _ = tx.send(StreamChunk::Delta("Reading file.\n".into()));
            let _ = tx.send(StreamChunk::ToolCallDelta(ToolCall {
                id: "c1".into(),
                name: "read_file".into(),
                arguments: r#"{"path": "hello.txt"}"#.into(),
            }));
            let _ = tx.send(StreamChunk::Delta("Proposing edit.\n".into()));
            let _ = tx.send(StreamChunk::ToolCallDelta(ToolCall {
                id: "c2".into(),
                name: "propose_file_edit".into(),
                arguments: r#"{"path": "hello.txt", "new_content": "new content\n"}"#.into(),
            }));
        }
        let _ = tx.send(StreamChunk::Done);
        Ok(())
    }
}

fn temp_dir() -> std::path::PathBuf {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "meow-engine-luna-test-{}-{}",
        std::process::id(),
        n
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Pump `poll_stream` until `cond` holds or a timeout elapses.
fn drain_until(engine: &mut LunaEngine, mut cond: impl FnMut(&LunaEngine) -> bool) {
    for _ in 0..500 {
        engine.poll_stream();
        if cond(engine) {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("timed out waiting for condition");
}

#[test]
fn controlled_loop_writes_file_and_auto_saves_session() {
    let dir = temp_dir();
    std::fs::write(dir.join("hello.txt"), "old content\n").unwrap();

    let mut engine = LunaEngine::new();
    engine.luna_mode = LunaMode::Controlled;
    engine.tool_executor = ToolExecutor::with_root(dir.clone()).unwrap();
    engine.session_store = SessionStore::with_dir(dir.clone()).unwrap();
    engine.test_provider = Some(Box::new(MockProvider::new()));

    start_turn(
        &mut engine,
        ChatMessage::text(Role::User, "edit hello.txt"),
        Arc::new(move || {}),
    );

    // Wait for DiffProposed.
    drain_until(&mut engine, |e| e.pending_diff.is_some());
    let diff = engine.pending_diff.clone().expect("pending diff");
    assert_eq!(diff.path.file_name().unwrap(), "hello.txt");
    assert!(diff.diff.contains("-old content"));
    assert!(diff.diff.contains("+new content"));

    // File not yet written (approval required).
    assert_eq!(
        std::fs::read_to_string(dir.join("hello.txt")).unwrap(),
        "old content\n"
    );

    // Accept -> the runner applies the diff and emits FileModified + Done.
    engine.respond_to_diff(DiffResponse::Accept);
    drain_until(&mut engine, |e| !e.streaming);
    assert!(!engine.streaming);
    assert_eq!(
        std::fs::read_to_string(dir.join("hello.txt")).unwrap(),
        "new content\n"
    );

    // Done auto-saved the session.
    let ids = engine.list_saved_sessions();
    assert_eq!(ids.len(), 1);
    assert_eq!(ids[0].title, "edit hello.txt");
}

#[test]
fn cancel_while_awaiting_diff_unblocks_without_deadlock() {
    let dir = temp_dir();
    std::fs::write(dir.join("hello.txt"), "old content\n").unwrap();

    let mut engine = LunaEngine::new();
    engine.luna_mode = LunaMode::Controlled;
    engine.tool_executor = ToolExecutor::with_root(dir.clone()).unwrap();
    engine.test_provider = Some(Box::new(MockProvider::new()));

    start_turn(
        &mut engine,
        ChatMessage::text(Role::User, "edit"),
        Arc::new(move || {}),
    );

    drain_until(&mut engine, |e| e.pending_diff.is_some());
    engine.stop_stream();

    drain_until(&mut engine, |e| !e.streaming);
    assert!(!engine.streaming);
    // File must not be written after a cancel/reject.
    assert_eq!(
        std::fs::read_to_string(dir.join("hello.txt")).unwrap(),
        "old content\n"
    );
}

#[test]
fn session_save_load_delete_round_trip() {
    let dir = temp_dir();
    let mut engine = LunaEngine::new();
    engine.tool_executor = ToolExecutor::with_root(dir.clone()).unwrap();
    engine.session_store = SessionStore::with_dir(dir.clone()).unwrap();
    engine.session_id = "sess-test".to_string();
    engine
        .session
        .messages
        .push(ChatMessage::text(Role::User, "hello world"));

    engine.save_current_session().unwrap();
    let ids: Vec<_> = engine
        .list_saved_sessions()
        .into_iter()
        .map(|s| s.session_id)
        .collect();
    assert_eq!(ids, vec!["sess-test".to_string()]);

    let mut loaded = LunaEngine::new();
    loaded.tool_executor = ToolExecutor::with_root(dir.clone()).unwrap();
    loaded.session_store = SessionStore::with_dir(dir.clone()).unwrap();
    loaded.load_saved_session("sess-test").unwrap();
    assert_eq!(loaded.session_id, "sess-test");
    assert_eq!(loaded.session.messages.len(), 1);
    assert_eq!(loaded.session.messages[0].role, Role::User);

    engine.delete_saved_session("sess-test").unwrap();
    assert!(engine.list_saved_sessions().is_empty());
}
