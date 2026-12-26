//! Tests for [`RunnerInner`](crate::loop_runner::runner_inner::RunnerInner).

use crate::error::LunaError;
use crate::event::WakeCallback;
use crate::loop_runner::runner::LoopEvent;
use crate::loop_runner::runner_inner::RunnerInner;
use crate::provider::LlmProvider;
use crate::types::{
    CancelToken, ChatMessage, ChatRequest, ChatSession, Role, StreamChunk, ToolCall,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};

/// Mock provider that captures the request and returns scripted chunks.
/// The `call_count` tracks how many times `stream_chat` was invoked so
/// tests can return different chunks per turn.
struct MockProvider {
    captured_request: Arc<Mutex<Option<ChatRequest>>>,
    call_count: AtomicUsize,
    chunks_per_call: Vec<Vec<StreamChunk>>,
}

impl MockProvider {
    fn new(chunks_per_call: Vec<Vec<StreamChunk>>) -> Self {
        Self {
            captured_request: Arc::new(Mutex::new(None)),
            call_count: AtomicUsize::new(0),
            chunks_per_call,
        }
    }

    fn captured(&self) -> Option<ChatRequest> {
        self.captured_request.lock().unwrap().clone()
    }

    /// Clone the `captured_request` handle for test assertions (the provider
    /// itself is moved into `RunnerInner::run` and consumed).
    fn clone_inner(&self) -> MockProvider {
        MockProvider {
            captured_request: Arc::clone(&self.captured_request),
            call_count: AtomicUsize::new(0),
            chunks_per_call: Vec::new(),
        }
    }
}

impl LlmProvider for MockProvider {
    fn name(&self) -> &'static str {
        "mock"
    }

    fn stream_chat(
        &self,
        req: ChatRequest,
        tx: mpsc::Sender<StreamChunk>,
        _cancel: CancelToken,
    ) -> Result<(), LunaError> {
        *self.captured_request.lock().unwrap() = Some(req);
        let n = self.call_count.fetch_add(1, Ordering::Relaxed);
        let chunks = self.chunks_per_call.get(n).cloned().unwrap_or_default();
        for chunk in chunks {
            let _ = tx.send(chunk);
        }
        let _ = tx.send(StreamChunk::Done);
        Ok(())
    }
}

fn make_inner(max_turns: usize, max_tokens: u32) -> RunnerInner {
    RunnerInner {
        executor: crate::tools::ToolExecutor::new().expect("workspace root accessible"),
        max_turns,
        max_tokens,
        temperature: 0.2,
        cancel: CancelToken::new(),
        active_skills: String::new(),
        diff_tx: mpsc::channel().0,
        response_rx: mpsc::channel().1,
    }
}

#[allow(clippy::type_complexity)]
fn make_events() -> (Arc<Mutex<Vec<LoopEvent>>>, Box<dyn FnMut(LoopEvent) + Send>) {
    let events = Arc::new(Mutex::new(Vec::new()));
    let events_clone = events.clone();
    let on_event: Box<dyn FnMut(LoopEvent) + Send> = Box::new(move |e| {
        events_clone.lock().unwrap().push(e);
    });
    (events, on_event)
}

fn wake() -> WakeCallback {
    Arc::new(move || {})
}

#[test]
fn trailing_empty_assistant_is_stripped_before_stream_chat() {
    let provider = MockProvider::new(vec![vec![StreamChunk::Done]]);
    let provider_clone = provider.clone_inner();

    let mut session = ChatSession::new("test-provider", "test-model");
    session
        .messages
        .push(ChatMessage::text(Role::User, "hello"));
    session
        .messages
        .push(ChatMessage::text(Role::Assistant, ""));

    let (_events, on_event) = make_events();
    let mut inner = make_inner(8, 4096);

    let result = inner.run(Box::new(provider), session, on_event, wake());

    let captured = provider_clone.captured().expect("provider was called");
    let msgs = captured.messages;
    // The trailing empty assistant should have been stripped.
    assert!(
        !msgs
            .iter()
            .any(|m| m.role == Role::Assistant && m.text_concat().trim().is_empty())
    );
    // The last message should be the user message.
    assert_eq!(msgs.last().unwrap().role, Role::User);
    assert!(result.final_text.is_empty());
    assert!(!result.cancelled);
}

#[test]
fn duplicate_tool_call_loop_breaker_emits_done() {
    // Turn 1: model emits read_file("a.txt"). Tool executes.
    // Turn 2: model emits the same read_file("a.txt") — duplicate, loop breaker injects note and breaks.
    let turn1_chunks = vec![StreamChunk::ToolCallDelta(ToolCall {
        id: "c1".into(),
        name: "read_file".into(),
        arguments: r#"{"path": "a.txt"}"#.into(),
    })];
    let turn2_chunks = vec![StreamChunk::ToolCallDelta(ToolCall {
        id: "c2".into(),
        name: "read_file".into(),
        arguments: r#"{"path": "a.txt"}"#.into(),
    })];
    let provider = MockProvider::new(vec![turn1_chunks, turn2_chunks]);

    let mut session = ChatSession::new("test-provider", "test-model");
    session
        .messages
        .push(ChatMessage::text(Role::User, "read a.txt"));

    let (events, on_event) = make_events();
    let mut inner = make_inner(8, 4096);

    let result = inner.run(Box::new(provider), session, on_event, wake());

    let evts = events.lock().unwrap();
    // Done should be emitted after the loop breaker breaks.
    assert!(evts.iter().any(|e| matches!(e, LoopEvent::Done)));
    assert!(!result.cancelled);
}

#[test]
fn reaching_max_turns_always_emits_done() {
    // Provider always emits a tool call, never finishes.
    let chunks = vec![StreamChunk::ToolCallDelta(ToolCall {
        id: "c1".into(),
        name: "read_file".into(),
        arguments: r#"{"path": "a.txt"}"#.into(),
    })];
    let provider = MockProvider::new(vec![chunks; 4]); // 4 turns of tool calls

    let mut session = ChatSession::new("test-provider", "test-model");
    session
        .messages
        .push(ChatMessage::text(Role::User, "read a.txt"));

    let (events, on_event) = make_events();
    let mut inner = make_inner(1, 4096); // Only 1 turn allowed

    let result = inner.run(Box::new(provider), session, on_event, wake());

    let evts = events.lock().unwrap();
    // Even though max_turns was reached, Done should have been emitted.
    assert!(evts.iter().any(|e| matches!(e, LoopEvent::Done)));
    assert_eq!(result.turns_used, 1);
    assert!(!result.cancelled);
}

#[test]
fn max_tokens_is_passed_to_provider_request() {
    let provider = MockProvider::new(vec![vec![StreamChunk::Done]]);
    let provider_clone = provider.clone_inner();

    let mut session = ChatSession::new("test-provider", "test-model");
    session
        .messages
        .push(ChatMessage::text(Role::User, "hello"));

    let (_events, on_event) = make_events();
    let mut inner = make_inner(8, 8192);

    let _ = inner.run(Box::new(provider), session, on_event, wake());

    let captured = provider_clone.captured().expect("provider was called");
    assert_eq!(captured.max_tokens, 8192);
}
