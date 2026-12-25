//! `RunnerInner::run` — the turn loop execution.
//!
//! Split out of `runner_inner.rs` to keep each file under the 300 LOC cap.

use crate::event::WakeCallback;
use crate::loop_runner::runner::{LoopEvent, LoopResult};
use crate::loop_runner::runner_tools::{feed_tool_result, parse_tool_calls};
use crate::loop_runner::tool_schema::{ToolSchemaFormat, tool_schemas};
use crate::provider::LlmProvider;
use crate::types::{ChatMessage, Role, StreamChunk, ToolCall};
use std::collections::HashSet;
use std::sync::{Arc, mpsc};
use std::thread;

impl crate::loop_runner::runner_inner::RunnerInner {
    /// Run the turn loop to completion.
    pub(super) fn run(
        &mut self,
        provider: Box<dyn LlmProvider>,
        mut session: crate::types::ChatSession,
        mut on_event: Box<dyn FnMut(LoopEvent) + Send>,
        wake: WakeCallback,
    ) -> LoopResult {
        let mut turns_used = 0usize;
        let mut final_text = String::new();
        let mut cancelled = false;
        let mut done_emitted = false;

        // Strip a trailing empty assistant placeholder so the LLM never sees
        // [System, User, Assistant("")] which invites thinking-model loops.
        if let Some(last) = session.messages.last()
            && last.role == Role::Assistant
            && last.text_concat().trim().is_empty()
        {
            session.messages.pop();
        }

        // Native tool schemas attached to every provider request.
        let req_tools = tool_schemas(ToolSchemaFormat::OpenAI);

        // Share the provider across turns via Arc.
        let provider = Arc::new(provider);

        // Duplicate tool-call loop breaker.
        let mut seen_calls: HashSet<(String, String)> = HashSet::new();

        while turns_used < self.max_turns && !self.cancel.is_cancelled() {
            turns_used += 1;

            let req = self.build_request(&session, &req_tools);

            // --- Stream: producer thread -> channel -> consumer loop ---
            let (stream_tx, stream_rx) = mpsc::channel::<StreamChunk>();
            let stream_tx_producer = stream_tx.clone();
            let stream_tx_err = stream_tx.clone();
            let cancel_net = self.cancel.clone();
            let provider_clone = provider.clone();
            let provider_req = req.clone(); // ChatRequest is Clone

            let _producer = thread::spawn(move || {
                let result =
                    provider_clone.stream_chat(provider_req, stream_tx_producer, cancel_net);
                if let Err(e) = result {
                    let _ = stream_tx_err.send(StreamChunk::Error(e.to_string()));
                }
                // Ensure the consumer sees Done even if the provider doesn't send it.
                let _ = stream_tx.send(StreamChunk::Done);
            });

            let mut assistant_text = String::new();
            let mut tool_calls: Vec<ToolCall> = Vec::new();
            let mut stream_err: Option<String> = None;

            for chunk in stream_rx {
                if self.cancel.is_cancelled() {
                    cancelled = true;
                    break;
                }
                match chunk {
                    StreamChunk::Delta(text) => {
                        assistant_text.push_str(&text);
                        on_event(LoopEvent::Delta { text: text.clone() });
                        wake();
                    }
                    StreamChunk::ThinkingDelta(text) => {
                        // Thinking tokens are never appended to assistant_text,
                        // so they never pollute text-fallback tool-call parsing
                        // or message history.
                        on_event(LoopEvent::ThinkingDelta { text: text.clone() });
                        wake();
                    }
                    StreamChunk::ToolCallDelta(tc) => {
                        tool_calls.push(tc.clone());
                        on_event(LoopEvent::ToolCall {
                            name: tc.name.clone(),
                            arguments: tc.arguments.clone(),
                        });
                        wake();
                    }
                    StreamChunk::Done => break,
                    StreamChunk::Error(e) => {
                        stream_err = Some(e);
                        break;
                    }
                    StreamChunk::Usage(u) => {
                        on_event(LoopEvent::Usage { usage: u });
                        wake();
                    }
                }
            }

            // If the provider didn't emit ToolCallDelta chunks, parse tool
            // calls from the accumulated text (deterministic JSON format).
            if tool_calls.is_empty() && !assistant_text.is_empty() {
                tool_calls = parse_tool_calls(&assistant_text);
            }

            if let Some(e) = stream_err {
                on_event(LoopEvent::Error(e));
                done_emitted = true;
                break;
            }
            if cancelled {
                break;
            }

            // No tool calls: the assistant is done.
            if tool_calls.is_empty() {
                final_text = assistant_text.clone();
                if !assistant_text.is_empty() {
                    session
                        .messages
                        .push(ChatMessage::text(Role::Assistant, assistant_text));
                }
                on_event(LoopEvent::Done);
                done_emitted = true;
                break;
            }

            // Add the assistant message (with tool calls) to the conversation.
            session
                .messages
                .push(ChatMessage::text(Role::Assistant, assistant_text));

            // Duplicate tool-call loop breaker.
            let all_duplicates = !tool_calls.is_empty()
                && tool_calls
                    .iter()
                    .all(|tc| seen_calls.contains(&(tc.name.clone(), tc.arguments.clone())));
            if all_duplicates {
                feed_tool_result(
                    self,
                    "loop_breaker",
                    "Tool already executed with identical arguments; synthesize your final answer now.",
                    &mut session,
                    &mut on_event,
                );
                break;
            }

            // Execute each tool call in order.
            self.execute_tool_calls(
                &tool_calls,
                &mut seen_calls,
                wake.clone(),
                &mut session,
                &mut on_event,
                &mut cancelled,
            );
            if cancelled {
                break;
            }
        }

        // Always emit Done when the loop exits without having done so.
        if !done_emitted && !cancelled {
            on_event(LoopEvent::Done);
        }

        LoopResult {
            turns_used,
            cancelled,
            final_text,
        }
    }
}
