//! Live multi-turn tool-calling agent loop.
//!
//! `AgentLoopRunner` drives a strict turn-capped conversation between the LLM
//! and the scoped [`ToolExecutor`](crate::tools::ToolExecutor). On each turn it
//! streams LLM output, accumulates tool-call deltas, dispatches deterministic
//! tool calls, and feeds `ToolResult` messages back into the conversation.
//! When `propose_file_edit` is invoked it emits [`LoopEvent::DiffProposed`]
//! and blocks on a channel until the user explicitly accepts or rejects —
//! unapproved diffs are never written to disk.
//!
//! Pure `std::thread` + `std::sync::mpsc`: zero `gpui`, `tokio`, `rmpv`,
//! `nvim`.

mod runner;
mod runner_inner;
mod runner_inner_run;
mod runner_tools;
mod tool_schema;

#[cfg(test)]
mod runner_inner_tests;

pub use runner::{AgentLoopRunner, DiffResponse, LoopEvent, LoopHandle, LoopResult};
pub use tool_schema::{ToolSchemaFormat, tool_schemas};
