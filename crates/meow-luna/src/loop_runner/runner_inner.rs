//! `RunnerInner` — the background-thread execution logic for [`AgentLoopRunner`].
//!
//! Runs the turn loop: streams LLM output, accumulates tool-call deltas,
//! dispatches deterministic tool calls, and feeds `ToolResult` messages back
//! into the conversation. When `propose_file_edit` is invoked it blocks on a
//! channel until the user accepts or rejects.

use std::collections::HashSet;

use crate::event::WakeCallback;
use crate::loop_runner::runner::{AGENT_ID, LoopEvent, LoopResult};
use crate::loop_runner::runner_tools::{
    ToolExecResult, execute_tool, feed_tool_result, parse_tool_calls, wait_for_response,
};
use crate::loop_runner::tool_schema::{ToolSchemaFormat, tool_schemas};
use crate::provider::LlmProvider;
use crate::tools::{PendingDiff, ToolExecutor, apply_pending_diff};
use crate::types::{ChatMessage, ChatRequest, Role, StreamChunk, ToolCall};
use std::sync::{Arc, mpsc};
use std::thread;

/// Internal state for the background thread.
pub(super) struct RunnerInner {
    pub(super) executor: ToolExecutor,
    pub(super) max_turns: usize,
    pub(super) max_tokens: u32,
    pub(super) cancel: crate::types::CancelToken,
    pub(super) diff_tx: mpsc::Sender<PendingDiff>,
    pub(super) response_rx: mpsc::Receiver<crate::loop_runner::runner::DiffResponse>,
}

impl RunnerInner {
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

        // Native tool schemas attached to every provider request (OpenAI-compatible
        // `"tools"` + `"tool_choice": "auto"`). Models that support native function
        // calling use these; the crisp system prompt below covers local models that
        // don't.
        let req_tools = tool_schemas(ToolSchemaFormat::OpenAI);

        // Share the provider across turns via Arc so it can be moved into
        // the producer thread each turn without being consumed.
        let provider = Arc::new(provider);

        // Duplicate tool-call loop breaker: keys are (tool_name, canonical_arguments).
        // If every tool call in a turn was already executed identically earlier
        // in this run, we inject a system note instead of re-executing, and if
        // the model still repeats on the next turn we break out cleanly.
        let mut seen_calls: HashSet<(String, String)> = HashSet::new();

        while turns_used < self.max_turns && !self.cancel.is_cancelled() {
            turns_used += 1;

            // Build the request: crisp system prompt + conversation history.
            // Native tools are attached via `req.tools` (see below); we do not
            // dump the raw JSON schemas into the system prompt, which keeps the
            // context small and avoids prompt-format drift.
            let mut messages: Vec<ChatMessage> = vec![ChatMessage::text(
                Role::System,
                "You are a coding agent with access to workspace tools (read_file, list_dir, search_workspace, propose_file_edit, run_verification). \
                Call them natively when the provider supports function calling; otherwise emit exactly one JSON object per line: \
                {\"tool\": \"tool_name\", \"arguments\": { ... }}. After each tool result, continue or finish.",
            )];
            messages.extend(session.messages.clone());

            let req = ChatRequest {
                messages,
                model: session.model.clone(),
                temperature: 0.2,
                max_tokens: self.max_tokens,
                tools: req_tools.clone(),
            };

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

            // Duplicate tool-call loop breaker: if every tool call in this
            // turn was already executed identically earlier in this run, do
            // not re-execute — inject a system note so the model synthesizes
            // its final answer instead of looping.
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

            // Execute each tool call in order. Skip any single call that
            // repeats an identical (name, args) pair already seen this run.
            for tc in &tool_calls {
                if self.cancel.is_cancelled() {
                    cancelled = true;
                    break;
                }
                if seen_calls.contains(&(tc.name.clone(), tc.arguments.clone())) {
                    feed_tool_result(
                        self,
                        &tc.name,
                        "Tool already executed with identical arguments; skipping duplicate.",
                        &mut session,
                        &mut on_event,
                    );
                    continue;
                }
                seen_calls.insert((tc.name.clone(), tc.arguments.clone()));
                match execute_tool(self, tc) {
                    Ok(ToolExecResult::Done(result)) => {
                        feed_tool_result(self, &tc.name, &result, &mut session, &mut on_event);
                    }
                    Ok(ToolExecResult::NeedsApproval(diff)) => {
                        // Emit DiffProposed and block until the user responds.
                        let _ = self.diff_tx.send(diff.clone());
                        on_event(LoopEvent::DiffProposed(diff.clone()));
                        wake();

                        let user_choice = wait_for_response(self);
                        match user_choice {
                            Some(super::DiffResponse::Accept) => {
                                match apply_pending_diff(&self.executor, AGENT_ID, &diff) {
                                    Ok(()) => {
                                        on_event(LoopEvent::FileModified(diff.path.clone()));
                                        feed_tool_result(
                                            self,
                                            &tc.name,
                                            "Applied",
                                            &mut session,
                                            &mut on_event,
                                        );
                                    }
                                    Err(e) => {
                                        feed_tool_result(
                                            self,
                                            &tc.name,
                                            &format!("Apply failed: {e}"),
                                            &mut session,
                                            &mut on_event,
                                        );
                                    }
                                }
                            }
                            Some(super::DiffResponse::Reject(reason)) => {
                                feed_tool_result(
                                    self,
                                    &tc.name,
                                    &format!("Rejected: {reason}"),
                                    &mut session,
                                    &mut on_event,
                                );
                            }
                            None => {
                                // Channel closed or cancelled — abort the loop.
                                cancelled = true;
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        feed_tool_result(
                            self,
                            &tc.name,
                            &format!("Tool error: {e}"),
                            &mut session,
                            &mut on_event,
                        );
                    }
                }
                if cancelled {
                    break;
                }
            }

            if cancelled {
                break;
            }
        }

        // Always emit Done when the loop exits without having done so
        // (e.g. max_turns reached or duplicate-loop break), so the UI never
        // stays stuck in streaming = true.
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
