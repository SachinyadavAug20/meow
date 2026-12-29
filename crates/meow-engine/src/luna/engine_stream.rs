//! Stream event handling for [`LunaEngine`](crate::luna::engine::LunaEngine).
//!
//! `poll_stream` drains the `mpsc` receiver and folds live loop events into
//! the session. Tool-call + tool-result pairs are merged into a single
//! [`ToolTraceEntry`] instead of emitting duplicate "result" rows.

use crate::luna::engine::LunaEngine;
use crate::luna::engine_undo::{is_tool_result_ok, truncate};
use meow_luna::tools::PendingDiff;
use meow_luna::types::{ChatMessage, Role, TokenUsage};
use meow_luna::{UsageRecord, append_record};
use serde_json;
use std::path::PathBuf;

/// Inbound event from the background streaming thread or the live agent loop.
#[derive(Debug, Clone)]
pub enum StreamEvent {
    /// Incremental text delta from the LLM.
    Delta(String),
    /// Incremental reasoning/thinking delta (never sent back in follow-up prompts).
    ThinkingDelta(String),
    /// A tool call emitted by the LLM (live loop only).
    ToolCall { name: String, arguments: String },
    /// Result of a tool execution fed back to the conversation.
    ToolResult { tool: String, result: String },
    /// Final token usage for the completed request.
    Usage(TokenUsage),
    /// A `propose_file_edit` diff awaiting user approval (live loop only).
    DiffProposed(PendingDiff),
    /// An approved diff was applied to disk; the matching open buffer should
    /// be reloaded.
    FileModified(PathBuf),
    /// Stream completed normally (no more tool calls).
    Done,
    /// Stream terminated with an error.
    Error(String),
}

/// A compact, tool-execution trace row rendered in the chat stream.
#[derive(Debug, Clone)]
pub struct ToolTraceEntry {
    pub tool: String,
    /// Raw arguments JSON (stored so an expanded trace can re-show them).
    pub arguments: String,
    pub summary: String,
    pub ok: bool,
    pub output_preview: String,
}

/// Extract a concise human-readable target from tool arguments JSON.
///
/// Looks for `path`, `query`, `cmd`, or the first string field, truncated to
/// <= 48 chars. Falls back to `"(args)"`.
pub(crate) fn extract_tool_summary(arguments: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(arguments) else {
        return "(args)".to_string();
    };
    let obj = match value {
        serde_json::Value::Object(m) => m,
        _ => return "(args)".to_string(),
    };
    for key in ["path", "query", "cmd"] {
        if let Some(serde_json::Value::String(s)) = obj.get(key)
            && !s.is_empty()
        {
            return truncate(s, 48);
        }
    }
    // Fall back to the first string field.
    for (_, v) in obj {
        if let serde_json::Value::String(s) = v
            && !s.is_empty()
        {
            return truncate(&s, 48);
        }
    }
    "(args)".to_string()
}

impl LunaEngine {
    /// Drain the `mpsc` receiver and fold live loop events into the session.
    /// Returns `true` if any state changed (caller should `cx.notify()`).
    pub fn poll_stream(&mut self) -> bool {
        let mut changed = false;
        let rx = match &mut self.rx {
            Some(rx) => rx,
            None => return false,
        };
        loop {
            match rx.try_recv() {
                Ok(StreamEvent::Delta(text)) => {
                    changed = true;
                    match self.session.messages.last_mut() {
                        Some(msg) if msg.role == Role::Assistant => {
                            msg.push_text(&text);
                        }
                        _ => {
                            self.session
                                .messages
                                .push(ChatMessage::text(Role::Assistant, text));
                        }
                    }
                }
                Ok(StreamEvent::ThinkingDelta(text)) => {
                    changed = true;
                    match self.session.messages.last_mut() {
                        Some(msg) if msg.role == Role::Assistant => {
                            msg.push_thinking(&text);
                        }
                        _ => {
                            let mut msg = ChatMessage::text(Role::Assistant, "");
                            msg.push_thinking(&text);
                            self.session.messages.push(msg);
                        }
                    }
                }
                Ok(StreamEvent::ToolCall { name, arguments }) => {
                    changed = true;
                    let summary = extract_tool_summary(&arguments);
                    self.tool_traces.push(ToolTraceEntry {
                        tool: name.clone(),
                        arguments: arguments.clone(),
                        summary,
                        ok: true,
                        output_preview: String::new(),
                    });
                }
                Ok(StreamEvent::ToolResult { tool, result }) => {
                    changed = true;
                    let ok = is_tool_result_ok(&result);
                    // Update the most recent matching ToolCall row instead of
                    // pushing a duplicate "result" row. Only push a new row if
                    // no pending ToolCall row matched.
                    let mut matched = false;
                    if let Some(entry) = self
                        .tool_traces
                        .iter_mut()
                        .rev()
                        .find(|e| e.tool == tool && e.output_preview.is_empty())
                    {
                        entry.ok = ok;
                        entry.output_preview = truncate(&result, 240);
                        matched = true;
                    }
                    if !matched {
                        self.tool_traces.push(ToolTraceEntry {
                            tool,
                            arguments: String::new(),
                            summary: "result".to_string(),
                            ok,
                            output_preview: truncate(&result, 240),
                        });
                    }
                }
                Ok(StreamEvent::Usage(usage)) => {
                    changed = true;
                    // Providers (Gemini, Anthropic) send cumulative per-turn
                    // usage, so replace rather than accumulate to avoid
                    // multiplying across chunks.
                    self.usage.prompt = usage.prompt;
                    self.usage.completion = usage.completion;
                    self.usage.total = usage.total;
                }
                Ok(StreamEvent::DiffProposed(diff)) => {
                    changed = true;
                    self.pending_diff = Some(diff);
                }
                Ok(StreamEvent::FileModified(path)) => {
                    changed = true;
                    self.modified_files.push(path);
                }
                Ok(StreamEvent::Done) => {
                    changed = true;
                    self.streaming = false;
                    self.pop_trailing_empty_assistant();
                    self.rx = None;
                    self.wake_rx = None;
                    self.loop_handle = None;
                    self.loop_cancel = None;
                    // Write one zero-content usage record to the local ledger
                    // when a turn completes. Never stores prompt text, files,
                    // or keys.
                    if let (Some(profile), Some(start)) =
                        (self.config.profile(), self.turn_start.take())
                    {
                        let latency_ms = start.elapsed().as_millis() as u64;
                        let record = UsageRecord::new(
                            profile.kind.label(),
                            &self.session.model,
                            self.config.is_local_only(),
                            self.usage.prompt,
                            self.usage.completion,
                            latency_ms,
                            self.secrets_redacted as u32,
                        );
                        append_record(&record);
                    }
                    self.secrets_redacted = 0;
                    if !self.session.messages.is_empty() {
                        let _ = self.save_current_session();
                    }
                    break;
                }
                Ok(StreamEvent::Error(e)) => {
                    changed = true;
                    self.error = Some(e);
                    self.streaming = false;
                    self.pop_trailing_empty_assistant();
                    self.rx = None;
                    self.wake_rx = None;
                    self.loop_handle = None;
                    self.loop_cancel = None;
                    if !self.session.messages.is_empty() {
                        let _ = self.save_current_session();
                    }
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    changed = true;
                    self.streaming = false;
                    self.pop_trailing_empty_assistant();
                    self.rx = None;
                    self.wake_rx = None;
                    self.loop_handle = None;
                    self.loop_cancel = None;
                    if !self.session.messages.is_empty() {
                        let _ = self.save_current_session();
                    }
                    break;
                }
            }
        }
        changed
    }

    /// Pop a trailing empty assistant placeholder so the session never stores
    /// `[.., Assistant("")]`.
    pub(crate) fn pop_trailing_empty_assistant(&mut self) {
        if let Some(last) = self.session.messages.last()
            && last.role == Role::Assistant
            && last.text_concat().trim().is_empty()
        {
            self.session.messages.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_call_and_result_merge_into_single_trace_entry() {
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = tx.send(StreamEvent::ToolCall {
            name: "read_file".to_string(),
            arguments: r#"{"path": "src/lib.rs"}"#.to_string(),
        });
        let _ = tx.send(StreamEvent::ToolResult {
            tool: "read_file".to_string(),
            result: "exit=Some(0) passed=true stdout=ok stderr=".to_string(),
        });

        let mut engine = LunaEngine::new();
        engine.rx = Some(rx);
        engine.streaming = true;

        engine.poll_stream();

        // Should have exactly 1 entry, merged from ToolCall + ToolResult.
        assert_eq!(engine.tool_traces.len(), 1);
        let entry = &engine.tool_traces[0];
        assert_eq!(entry.tool, "read_file");
        assert_eq!(entry.summary, "src/lib.rs");
        assert!(entry.ok);
        assert!(!entry.output_preview.is_empty());
    }

    #[test]
    fn tool_result_without_matching_call_still_pushed() {
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = tx.send(StreamEvent::ToolResult {
            tool: "read_file".to_string(),
            result: "Tool error: file not found".to_string(),
        });

        let mut engine = LunaEngine::new();
        engine.rx = Some(rx);
        engine.streaming = true;

        engine.poll_stream();

        // No matching ToolCall, so a separate entry is pushed.
        assert_eq!(engine.tool_traces.len(), 1);
        assert!(!engine.tool_traces[0].ok);
    }
}
