//! `RunnerInner` — the background-thread execution logic for [`AgentLoopRunner`].
//! Defines the [`RunnerInner`] struct and its helper methods. The [`run`](crate::loop_runner::runner_inner_run::RunnerInner::run)
//! method lives in `runner_inner_run.rs` to keep each file under the 300 LOC cap.

use crate::event::WakeCallback;
use crate::loop_runner::runner::{AGENT_ID, LoopEvent};
use crate::loop_runner::runner_tools::{execute_tool, feed_tool_result, wait_for_response};
use crate::project_rules::load_project_rules;
use crate::tools::{PendingDiff, ToolExecutor, apply_pending_diff};
use crate::types::{ChatMessage, ChatRequest, Role, ToolCall};
use std::collections::HashSet;

/// Internal state for the background thread.
pub(super) struct RunnerInner {
    pub(super) executor: ToolExecutor,
    pub(super) max_turns: usize,
    pub(super) max_tokens: u32,
    pub(super) temperature: f32,
    pub(super) cancel: crate::types::CancelToken,
    pub(super) diff_tx: std::sync::mpsc::Sender<PendingDiff>,
    pub(super) response_rx: std::sync::mpsc::Receiver<crate::loop_runner::runner::DiffResponse>,
    /// Active skills system-prompt section (bounded to ~4KB).
    pub(super) active_skills: String,
}

impl RunnerInner {
    /// Build the chat request for one turn: system prompt (with auto-loaded
    /// workspace project rules) + conversation history + native tool schemas.
    pub(super) fn build_request(
        &self,
        session: &crate::types::ChatSession,
        req_tools: &[serde_json::Value],
    ) -> ChatRequest {
        let mut messages: Vec<ChatMessage> = vec![ChatMessage::text(
            Role::System,
            "You are a coding agent with access to workspace tools (read_file, list_dir, search_workspace, propose_file_edit, run_verification). \
            Prefer native function calling when the provider supports it; otherwise emit exactly one JSON object per line: \
            {\"tool\": \"tool_name\", \"arguments\": { ... }}. \
            Read files before editing them, and use search_workspace before guessing paths. \
            Prefer targeted propose_file_edit old_str/new_str edits over rewriting whole files. \
            Run run_verification after code changes. Keep answers concise and grounded in observed files. \
            After each tool result, continue or finish.",
        )];
        if let Some(rules) = load_project_rules(&self.executor.root_path()) {
            messages[0].push_text(&format!(
                "\n\n## Project Rules ({})\n{}",
                rules.source_rel, rules.content
            ));
        }
        // Append enabled skills (bounded to ~4KB) so they power the assistant.
        if !self.active_skills.is_empty() {
            messages[0].push_text(&format!("\n\n{}", self.active_skills));
        }
        // Trim the oldest turns so long chats never silently hit a 400
        // context-length error. Reserve max_tokens plus a system-prompt
        // allowance, measured as chars/4. Operate on a clone so the stored
        // session history is never permanently trimmed.
        let budget = context_budget_tokens(&session.model);
        let reserve = self.max_tokens.saturating_add(512);
        let limit = budget.saturating_sub(reserve);
        let mut working: Vec<ChatMessage> = session.messages.clone();
        let mut total: u32 = working
            .iter()
            .map(|m| estimate_tokens(&m.text_concat()))
            .sum();
        let idx = 0;
        while total > limit && working.len() > 1 && idx < working.len() {
            let removed = working.remove(idx);
            total = total.saturating_sub(estimate_tokens(&removed.text_concat()));
        }
        messages.extend(working.clone());

        ChatRequest {
            messages,
            model: session.model.clone(),
            temperature: self.temperature,
            max_tokens: self.max_tokens,
            tools: req_tools.to_vec(),
        }
    }

    /// Handle a `NeedsApproval(diff)` tool result: emit `DiffProposed`, block
    /// for the user's accept/reject, then feed the outcome back into the
    /// conversation. Sets `cancelled` if the response channel closes.
    pub(super) fn handle_diff_proposed(
        &mut self,
        diff: &PendingDiff,
        tool_name: &str,
        wake: WakeCallback,
        session: &mut crate::types::ChatSession,
        on_event: &mut Box<dyn FnMut(LoopEvent) + Send>,
        cancelled: &mut bool,
    ) {
        let _ = self.diff_tx.send(diff.clone());
        on_event(LoopEvent::DiffProposed(diff.clone()));
        wake();

        let user_choice = wait_for_response(self);
        match user_choice {
            Some(super::DiffResponse::Accept) => {
                match apply_pending_diff(&self.executor, AGENT_ID, diff) {
                    Ok(()) => {
                        on_event(LoopEvent::FileModified(diff.path.clone()));
                        feed_tool_result(self, tool_name, "Applied", session, on_event);
                    }
                    Err(e) => {
                        feed_tool_result(
                            self,
                            tool_name,
                            &format!("Apply failed: {e}"),
                            session,
                            on_event,
                        );
                    }
                }
            }
            Some(super::DiffResponse::Reject(reason)) => {
                feed_tool_result(
                    self,
                    tool_name,
                    &format!("Rejected: {reason}"),
                    session,
                    on_event,
                );
            }
            None => {
                *cancelled = true;
            }
        }
    }

    /// Execute a batch of tool calls, skipping duplicates. Sets `cancelled`
    /// on cancellation or channel closure.
    pub(super) fn execute_tool_calls(
        &mut self,
        tool_calls: &[ToolCall],
        seen_calls: &mut HashSet<(String, String)>,
        wake: WakeCallback,
        session: &mut crate::types::ChatSession,
        on_event: &mut Box<dyn FnMut(LoopEvent) + Send>,
        cancelled: &mut bool,
    ) {
        for tc in tool_calls {
            if self.cancel.is_cancelled() {
                *cancelled = true;
                return;
            }
            if seen_calls.contains(&(tc.name.clone(), tc.arguments.clone())) {
                feed_tool_result(
                    self,
                    &tc.name,
                    "Tool already executed with identical arguments; skipping duplicate.",
                    session,
                    on_event,
                );
                continue;
            }
            seen_calls.insert((tc.name.clone(), tc.arguments.clone()));
            match execute_tool(self, tc) {
                Ok(crate::loop_runner::runner_tools::ToolExecResult::Done(result)) => {
                    feed_tool_result(self, &tc.name, &result, session, on_event);
                }
                Ok(crate::loop_runner::runner_tools::ToolExecResult::NeedsApproval(diff)) => {
                    self.handle_diff_proposed(
                        &diff,
                        &tc.name,
                        wake.clone(),
                        session,
                        on_event,
                        cancelled,
                    );
                    if *cancelled {
                        return;
                    }
                }
                Err(e) => {
                    feed_tool_result(
                        self,
                        &tc.name,
                        &format!("Tool error: {e}"),
                        session,
                        on_event,
                    );
                }
            }
        }
    }
}

/// Rough token estimate: 4 chars per token.
fn estimate_tokens(text: &str) -> u32 {
    text.len() as u32 / 4
}

/// Context budget (max tokens) for a model, mirrored from LunaEngine so the
/// runner can trim history without depending on meow-engine.
fn context_budget_tokens(model: &str) -> u32 {
    let m = model.to_lowercase();
    if m.contains("ollama")
        || m.contains("llama-3")
        || m.contains("llama-2")
        || m.contains("phi")
        || m.contains("gemma")
    {
        32_768
    } else {
        128_000
    }
}
