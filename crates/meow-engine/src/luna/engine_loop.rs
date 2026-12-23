//! Live agent-loop + direct-chat turn execution for [`LunaEngine`].
//!
//! Controlled mode drives [`AgentLoopRunner`](meow_luna::loop_runner::AgentLoopRunner)
//! so Luna invokes her 5 real tools and emits live `PendingDiff` approvals.
//! DirectChat mode keeps the fast single-turn runtime stream with zero tool
//! overhead.

use meow_luna::event::WakeCallback;
use meow_luna::loop_runner::{AgentLoopRunner, LoopEvent};
use meow_luna::provider::LlmProvider;
use meow_luna::types::CancelToken;
use std::sync::mpsc;

use crate::luna::engine::{LunaEngine, StreamEvent};

impl LunaEngine {
    /// Controlled-mode turn: spawn the live `AgentLoopRunner` on a background
    /// thread. Every `LoopEvent` is forwarded into `self.rx` as a
    /// `StreamEvent`; the runner invokes `wake` after each event so the UI
    /// redraws without polling.
    pub(crate) fn start_controlled_turn(
        &mut self,
        provider: Box<dyn LlmProvider>,
        wake: WakeCallback,
        max_tokens: u32,
    ) {
        let root = self.tool_executor.root_path();
        let session = self.session.clone();
        let (events_tx, events_rx) = mpsc::channel();
        let loop_cancel = CancelToken::new();
        let on_event = move |e: LoopEvent| {
            let se = match e {
                LoopEvent::Delta { text } => StreamEvent::Delta(text),
                LoopEvent::ToolCall { name, arguments } => {
                    StreamEvent::ToolCall { name, arguments }
                }
                LoopEvent::ToolResult { tool, result } => StreamEvent::ToolResult { tool, result },
                LoopEvent::DiffProposed(diff) => StreamEvent::DiffProposed(diff),
                LoopEvent::FileModified(path) => StreamEvent::FileModified(path),
                LoopEvent::Usage { usage } => StreamEvent::Usage(usage),
                LoopEvent::Done => StreamEvent::Done,
                LoopEvent::Error(err) => StreamEvent::Error(err),
            };
            let _ = events_tx.send(se);
        };
        let runner = AgentLoopRunner::with_root(root)
            .expect("workspace root accessible")
            .with_max_turns(8)
            .with_max_tokens(max_tokens)
            .with_cancel(loop_cancel.clone());
        let handle = runner.spawn(provider, session, Box::new(on_event), wake);
        self.loop_handle = Some(handle);
        self.loop_cancel = Some(loop_cancel);
        self.rx = Some(events_rx);
    }

    /// Direct-chat turn: fast single-turn runtime stream with zero tool
    /// overhead, preserving the existing behaviour for backwards
    /// compatibility.
    pub(crate) fn start_direct_turn(
        &mut self,
        provider: Box<dyn LlmProvider>,
        wake: WakeCallback,
        model: String,
        temperature: f32,
        max_tokens: u32,
    ) {
        let req = meow_luna::types::ChatRequest {
            messages: self.session.messages.clone(),
            model,
            temperature,
            max_tokens,
            tools: Vec::new(),
        };
        let (events_tx, events_rx) = mpsc::channel();
        let on_event = move |e: meow_luna::event::LunaEvent| {
            let se = match e {
                meow_luna::event::LunaEvent::Delta { text, .. } => StreamEvent::Delta(text),
                meow_luna::event::LunaEvent::Usage { usage, .. } => StreamEvent::Usage(usage),
                meow_luna::event::LunaEvent::Done { .. } => StreamEvent::Done,
                meow_luna::event::LunaEvent::Error { error, .. } => StreamEvent::Error(error),
                meow_luna::event::LunaEvent::ToolCall { .. } => return,
            };
            let _ = events_tx.send(se);
        };
        let request_id = self.runtime.start(provider, req, Box::new(on_event), wake);
        self.request_id = Some(request_id);
        self.rx = Some(events_rx);
    }

    /// Whether a live loop is currently running (Controlled mode).
    pub fn is_loop_running(&self) -> bool {
        self.loop_handle.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::luna::engine::LunaMode;
    use crate::luna::engine_provider::start_turn;
    use meow_luna::error::LunaError;
    use meow_luna::loop_runner::DiffResponse;
    use meow_luna::provider::LlmProvider;
    use meow_luna::session_store::SessionStore;
    use meow_luna::tools::ToolExecutor;
    use meow_luna::types::{CancelToken, ChatMessage, ChatRequest, Role, StreamChunk, ToolCall};
    use std::sync::Arc;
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
        engine.session_store = SessionStore::open(&dir).unwrap();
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
        engine.session_store = SessionStore::open(&dir).unwrap();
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
        loaded.session_store = SessionStore::open(&dir).unwrap();
        loaded.load_saved_session("sess-test").unwrap();
        assert_eq!(loaded.session_id, "sess-test");
        assert_eq!(loaded.session.messages.len(), 1);
        assert_eq!(loaded.session.messages[0].role, Role::User);

        engine.delete_saved_session("sess-test").unwrap();
        assert!(engine.list_saved_sessions().is_empty());
    }
}
