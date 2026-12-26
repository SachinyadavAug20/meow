//! Live agent-loop + direct-chat turn execution for [`LunaEngine`].
//!
//! Controlled mode drives [`AgentLoopRunner`](meow_luna::loop_runner::AgentLoopRunner)
//! so Luna invokes her 5 real tools and emits live `PendingDiff` approvals.
//! DirectChat mode keeps the fast single-turn runtime stream with zero tool
//! overhead.

use meow_luna::event::WakeCallback;
use meow_luna::loop_runner::{AgentLoopRunner, LoopEvent};
use meow_luna::project_rules::load_project_rules;
use meow_luna::provider::LlmProvider;
use meow_luna::types::{CancelToken, Role};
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
        temperature: f32,
        active_skills_section: String,
    ) {
        let root = self.tool_executor.root_path();
        let session = self.session.clone();
        let (events_tx, events_rx) = mpsc::channel();
        let loop_cancel = CancelToken::new();
        let on_event = move |e: LoopEvent| {
            let se = match e {
                LoopEvent::Delta { text } => StreamEvent::Delta(text),
                LoopEvent::ThinkingDelta { text } => StreamEvent::ThinkingDelta(text),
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
            .with_max_tokens(max_tokens)
            .with_temperature(temperature)
            .with_cancel(loop_cancel.clone())
            .with_active_skills(active_skills_section);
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
        active_skills_section: String,
    ) {
        // Auto-load workspace project rules (.meow/rules.md, else AGENTS.md)
        // and prepend a system message so Luna obeys workspace conventions in
        // DirectChat mode too.
        let mut system_prompt = "You are a helpful coding assistant.".to_string();
        if let Some(rules) = load_project_rules(&self.tool_executor.root_path()) {
            system_prompt.push_str(&format!(
                "\n\n## Project Rules ({})\n{}",
                rules.source_rel, rules.content
            ));
        }
        // Append enabled skills (bounded to ~4KB) so they power the assistant.
        if !active_skills_section.is_empty() {
            system_prompt.push_str(&format!("\n\n{}", active_skills_section));
        }

        let mut messages: Vec<meow_luna::types::ChatMessage> =
            vec![meow_luna::types::ChatMessage::text(
                meow_luna::types::Role::System,
                system_prompt,
            )];
        messages.extend(self.session.messages.clone());

        // Trim the oldest conversation turns so long chats never silently hit
        // a 400 context-length error. Keep the system message; reserve room
        // for the model's reply (max_tokens) plus a small allowance.
        let budget = LunaEngine::context_budget_tokens(&model);
        let reserve = max_tokens.saturating_add(512);
        let limit = budget.saturating_sub(reserve);
        let mut total: u32 = messages
            .iter()
            .map(|m| m.text_concat().len() as u32 / 4)
            .sum();
        while total > limit && messages.len() > 1 {
            if let Some(idx) = messages.iter().position(|m| m.role != Role::System) {
                let removed = messages.remove(idx);
                total = total.saturating_sub(removed.text_concat().len() as u32 / 4);
            } else {
                break;
            }
        }

        let req = meow_luna::types::ChatRequest {
            messages,
            model,
            temperature,
            max_tokens,
            tools: Vec::new(),
        };
        let (events_tx, events_rx) = mpsc::channel();
        let on_event = move |e: meow_luna::event::LunaEvent| {
            let se = match e {
                meow_luna::event::LunaEvent::Delta { text, .. } => StreamEvent::Delta(text),
                meow_luna::event::LunaEvent::ThinkingDelta { text, .. } => {
                    StreamEvent::ThinkingDelta(text)
                }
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
