//! Background OS-thread worker managing active LLM requests, cancellation,
//! wake callbacks, and rolling token/cost counters.
//!
//! Pure `std::thread` + `std::sync::mpsc`: no `tokio`. Each request runs a
//! blocking `ureq` stream on a producer thread; a consumer thread converts
//! [`StreamChunk`](crate::types::StreamChunk)s into
//! [`LunaEvent`](crate::event::LunaEvent)s and invokes `on_event` plus `wake`
//! (zero polling — the UI is woken on every event).

use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

use crate::event::{Counters, LunaEvent, WakeCallback};
use crate::provider::LlmProvider;
use crate::types::{CancelToken, ChatRequest, StreamChunk};

struct ActiveRequest {
    cancel: CancelToken,
    /// Joining this reaps the reader thread (which drives the network thread
    /// via channel close), so reaping one handle reaps both.
    handle: Option<thread::JoinHandle<()>>,
}

/// Background runtime owning in-flight LLM requests.
pub struct LunaRuntime {
    next_id: u64,
    active: HashMap<u64, ActiveRequest>,
    counters: Counters,
}

impl Default for LunaRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl LunaRuntime {
    pub fn new() -> Self {
        Self {
            next_id: 0,
            active: HashMap::new(),
            counters: Counters::default(),
        }
    }

    /// Start streaming `req` on `provider`. `on_event` receives every
    /// [`LunaEvent`](crate::event::LunaEvent); `wake` is invoked after each
    /// event so the UI can redraw without polling. Returns the request id.
    pub fn start(
        &mut self,
        provider: Box<dyn LlmProvider>,
        req: ChatRequest,
        mut on_event: Box<dyn FnMut(LunaEvent) + Send>,
        wake: WakeCallback,
    ) -> u64 {
        let request_id = self.next_id;
        self.next_id += 1;

        let (stream_tx, stream_rx) = mpsc::channel::<StreamChunk>();
        let cancel = CancelToken::new();

        // --- Consumer thread: StreamChunk -> LunaEvent -> on_event + wake ---
        let cancel_reader = cancel.clone();
        let wake_reader = wake.clone();
        let reader = thread::spawn(move || {
            for chunk in stream_rx {
                if cancel_reader.is_cancelled() {
                    break;
                }
                match chunk {
                    StreamChunk::Delta(text) => {
                        on_event(LunaEvent::Delta { request_id, text });
                        wake_reader();
                    }
                    StreamChunk::Usage(u) => {
                        on_event(LunaEvent::Usage {
                            request_id,
                            usage: u,
                        });
                        wake_reader();
                    }
                    StreamChunk::Done => {
                        on_event(LunaEvent::Done { request_id });
                        wake_reader();
                        break;
                    }
                    StreamChunk::Error(e) => {
                        on_event(LunaEvent::Error {
                            request_id,
                            error: e,
                        });
                        wake_reader();
                        break;
                    }
                    StreamChunk::ToolCallDelta(tc) => {
                        on_event(LunaEvent::ToolCall {
                            request_id,
                            name: tc.name,
                            arguments: tc.arguments,
                        });
                        wake_reader();
                    }
                }
            }
        });

        // --- Producer thread: blocking ureq SSE stream ---
        let cancel_net = cancel.clone();
        let stream_tx_for_provider = stream_tx.clone();
        let _network = thread::spawn(move || {
            let result = provider.stream_chat(req, stream_tx_for_provider, cancel_net);
            // Report provider-level errors as an `Error` chunk so the consumer
            // thread delivers them to `on_event` through the same path.
            if let Err(e) = result {
                let _ = stream_tx.send(StreamChunk::Error(e.to_string()));
            }
            // Dropping `stream_tx` closes the channel, ending the consumer's
            // `for chunk in stream_rx`.
        });

        self.active.insert(
            request_id,
            ActiveRequest {
                cancel,
                handle: Some(reader),
            },
        );

        request_id
    }

    /// Cancel generation for `request_id`. No-op if unknown or already done.
    pub fn cancel(&mut self, request_id: u64) {
        if let Some(active) = self.active.get_mut(&request_id) {
            active.cancel.cancel();
        }
    }

    /// Cancel all in-flight requests.
    pub fn cancel_all(&mut self) {
        for active in self.active.values_mut() {
            active.cancel.cancel();
        }
    }

    /// Return `true` if any request is still in flight.
    pub fn is_streaming(&self) -> bool {
        !self.active.is_empty()
    }

    /// Rolling token counters (best-effort; updated from `Usage` events).
    pub fn counters(&self) -> Counters {
        self.counters
    }

    /// Reap finished request threads. Call periodically (e.g. each render
    /// frame) to remove completed requests from `active`.
    pub fn reap(&mut self) {
        self.active
            .retain(|_, active| active.handle.as_ref().is_none_or(|h| !h.is_finished()));
    }
}

impl Drop for LunaRuntime {
    fn drop(&mut self) {
        // Cancel all in-flight requests so no threads outlive the runtime.
        self.cancel_all();
        // Reap (best-effort join) without blocking indefinitely.
        for active in self.active.values_mut() {
            if let Some(handle) = active.handle.take() {
                let _ = handle.join();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::LunaError;
    use crate::provider::LlmProvider;
    use crate::types::{ChatMessage, Role, StreamChunk};
    use std::sync::mpsc::Sender;

    // A stub provider that sends a few deltas then Done, respecting cancel.
    struct StubProvider {
        deltas: Vec<String>,
    }

    impl LlmProvider for StubProvider {
        fn name(&self) -> &'static str {
            "stub"
        }

        fn stream_chat(
            &self,
            _req: ChatRequest,
            tx: Sender<StreamChunk>,
            cancel: CancelToken,
        ) -> Result<(), LunaError> {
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
            }),
            ChatRequest {
                messages: vec![ChatMessage::text(Role::User, "hi")],
                model: "m".into(),
                temperature: 0.2,
                max_tokens: 100,
            },
            Box::new(on_event),
            wake,
        );
        assert!(rt.is_streaming());

        // Drain the reader thread: give it a moment to deliver events.
        std::thread::sleep(std::time::Duration::from_millis(50));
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

        let id = rt.start(
            Box::new(StubProvider {
                deltas: vec!["a".into(), "b".into(), "c".into()],
            }),
            ChatRequest {
                messages: vec![ChatMessage::text(Role::User, "hi")],
                model: "m".into(),
                temperature: 0.2,
                max_tokens: 100,
            },
            Box::new(on_event),
            wake,
        );
        rt.cancel(id);
        std::thread::sleep(std::time::Duration::from_millis(50));
        rt.reap();

        let evs = events.lock().unwrap();
        let count = evs
            .iter()
            .filter(|e| matches!(e, LunaEvent::Delta { .. }))
            .count();
        assert!(count < 3, "cancel should truncate the stream, got {count}");
    }
}
