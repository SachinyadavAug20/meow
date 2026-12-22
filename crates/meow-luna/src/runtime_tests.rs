//! Tests for [`crate::runtime::LunaRuntime`].
use crate::error::LunaError;
use crate::event::LunaEvent;
use crate::provider::LlmProvider;
use crate::runtime::LunaRuntime;
use crate::types::{CancelToken, ChatMessage, Role, StreamChunk};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

/// Wait (with a bounded poll loop) until `cond` returns true or the
/// deadline passes. Avoids fixed sleeps that flake under CPU load.
fn wait_until(mut cond: impl FnMut() -> bool, deadline: Instant) -> bool {
    while Instant::now() < deadline {
        if cond() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    cond()
}

// A stub provider that sends a few deltas then Done, respecting cancel.
// `gate` lets tests synchronize: the producer blocks on it before sending
// the first delta, so cancel can be guaranteed to take effect first.
struct StubProvider {
    deltas: Vec<String>,
    gate: Option<std::sync::Arc<std::sync::Barrier>>,
}

impl LlmProvider for StubProvider {
    fn name(&self) -> &'static str {
        "stub"
    }

    fn stream_chat(
        &self,
        _req: crate::types::ChatRequest,
        tx: Sender<StreamChunk>,
        cancel: CancelToken,
    ) -> Result<(), LunaError> {
        // Wait for the test to release the barrier so cancel can be set
        // before any delta is produced (deterministic truncation).
        if let Some(gate) = &self.gate {
            gate.wait();
        }
        for d in &self.deltas {
            if cancel.is_cancelled() {
                return Err(LunaError::Cancelled);
            }
            let _ = tx.send(StreamChunk::Delta(d.clone()));
        }
        if cancel.is_cancelled() {
            return Err(LunaError::Cancelled);
        }
        let _ = tx.send(StreamChunk::Done);
        Ok(())
    }
}

#[test]
fn runtime_delivers_deltas_then_done() {
    let mut rt = LunaRuntime::new();
    let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let events_c = events.clone();
    let on_event = move |e: LunaEvent| {
        events_c.lock().unwrap().push(e);
    };
    let wake = std::sync::Arc::new(|| {});

    let _id = rt.start(
        Box::new(StubProvider {
            deltas: vec!["ab".into(), "cd".into()],
            gate: None,
        }),
        crate::types::ChatRequest {
            messages: vec![ChatMessage::text(Role::User, "hi")],
            model: "m".into(),
            temperature: 0.2,
            max_tokens: 100,
            tools: Vec::new(),
        },
        Box::new(on_event),
        wake,
    );
    assert!(rt.is_streaming());

    // Wait deterministically for both deltas and Done instead of a fixed
    // sleep (thread scheduling under load can make a 50 ms sleep too short).
    let deadline = Instant::now() + Duration::from_secs(5);
    let saw_all = wait_until(
        || {
            let evs = events.lock().unwrap();
            let n_delta = evs
                .iter()
                .filter(|e| matches!(e, LunaEvent::Delta { .. }))
                .count();
            let done = evs.iter().any(|e| matches!(e, LunaEvent::Done { .. }));
            drop(evs);
            n_delta >= 2 && done
        },
        deadline,
    );
    assert!(saw_all, "timed out waiting for deltas + Done");
    rt.reap();

    let evs = events.lock().unwrap();
    let deltas: Vec<String> = evs
        .iter()
        .filter_map(|e| match e {
            LunaEvent::Delta { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(deltas, vec!["ab", "cd"]);
    assert!(evs.iter().any(|e| matches!(e, LunaEvent::Done { .. })));
    assert!(!rt.is_streaming());
}

#[test]
fn runtime_cancel_stops_stream() {
    let mut rt = LunaRuntime::new();
    let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let events_c = events.clone();
    let on_event = move |e: LunaEvent| {
        events_c.lock().unwrap().push(e);
    };
    let wake = std::sync::Arc::new(|| {});

    // Gate the producer so cancel is guaranteed to take effect before any
    // delta is produced (deterministic truncation under load).
    let gate = std::sync::Arc::new(std::sync::Barrier::new(2));
    let id = rt.start(
        Box::new(StubProvider {
            deltas: vec!["a".into(), "b".into(), "c".into()],
            gate: Some(std::sync::Arc::clone(&gate)),
        }),
        crate::types::ChatRequest {
            messages: vec![ChatMessage::text(Role::User, "hi")],
            model: "m".into(),
            temperature: 0.2,
            max_tokens: 100,
            tools: Vec::new(),
        },
        Box::new(on_event),
        wake,
    );

    // Cancel before releasing the barrier; the producer observes cancel as
    // soon as it is released and sends zero deltas.
    rt.cancel(id);
    gate.wait();

    // Wait until the request has been reaped (streaming stopped).
    let deadline = Instant::now() + Duration::from_secs(5);
    let stopped = wait_until(
        || {
            rt.reap();
            !rt.is_streaming()
        },
        deadline,
    );
    assert!(stopped, "timed out waiting for stream to stop after cancel");

    let evs = events.lock().unwrap();
    let count = evs
        .iter()
        .filter(|e| matches!(e, LunaEvent::Delta { .. }))
        .count();
    assert!(count < 3, "cancel should truncate the stream, got {count}");
}
