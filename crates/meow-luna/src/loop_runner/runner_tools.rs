//! Tool dispatch helpers for [`RunnerInner`](crate::loop_runner::runner_inner::RunnerInner).

use crate::control::plan_graph::PlanNode;
use crate::loop_runner::runner::{AGENT_ID, DiffResponse};
use crate::loop_runner::runner_inner::RunnerInner;
use crate::tools::{
    ExecutorError, ExecutorResult, PendingDiff, ProposeFileEditArgs, ReadFileArgs,
    VerificationOutcome, list_dir, propose_file_edit, run_verification, search_workspace,
};
use crate::types::ToolCall;
use serde_json::json;
use std::path::PathBuf;
use std::time::Duration;

/// Result of executing a single tool call.
pub(super) enum ToolExecResult {
    /// Tool executed normally; `result` is the text to feed back.
    Done(String),
    /// `propose_file_edit` produced a diff awaiting approval.
    NeedsApproval(PendingDiff),
}

/// Execute a single tool call via the scoped executor.
pub(super) fn execute_tool(inner: &RunnerInner, tc: &ToolCall) -> ExecutorResult<ToolExecResult> {
    match tc.name.as_str() {
        "read_file" => {
            let args: ReadFileArgs =
                serde_json::from_str(&tc.arguments).map_err(|e| ExecutorError::Io {
                    path: "<args>".to_string(),
                    reason: format!("bad read_file arguments: {e}"),
                })?;
            let content = inner.executor.read_file(AGENT_ID, args)?;
            Ok(ToolExecResult::Done(content))
        }
        "list_dir" => {
            let args: serde_json::Value =
                serde_json::from_str(&tc.arguments).map_err(|e| ExecutorError::Io {
                    path: "<args>".to_string(),
                    reason: format!("bad list_dir arguments: {e}"),
                })?;
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let entries = list_dir(&inner.executor, PathBuf::from(path))?;
            Ok(ToolExecResult::Done(entries.join("\n")))
        }
        "search_workspace" => {
            let args: serde_json::Value =
                serde_json::from_str(&tc.arguments).map_err(|e| ExecutorError::Io {
                    path: "<args>".to_string(),
                    reason: format!("bad search_workspace arguments: {e}"),
                })?;
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let matches = search_workspace(&inner.executor, query.to_string())?;
            Ok(ToolExecResult::Done(matches.join("\n")))
        }
        "propose_file_edit" => {
            let args: ProposeFileEditArgs =
                serde_json::from_str(&tc.arguments).map_err(|e| ExecutorError::Io {
                    path: "<args>".to_string(),
                    reason: format!("bad propose_file_edit arguments: {e}"),
                })?;
            let node = PlanNode::new(
                "loop-runner",
                "Loop runner edit",
                vec!["**".to_string()],
                vec![],
            );
            let diff = propose_file_edit(&inner.executor, AGENT_ID, &node, args)?;
            Ok(ToolExecResult::NeedsApproval(diff))
        }
        "run_verification" => {
            let args: serde_json::Value =
                serde_json::from_str(&tc.arguments).map_err(|e| ExecutorError::Io {
                    path: "<args>".to_string(),
                    reason: format!("bad run_verification arguments: {e}"),
                })?;
            let cmd = args.get("cmd").and_then(|v| v.as_str()).unwrap_or("");
            let outcome: VerificationOutcome =
                run_verification(&inner.executor, cmd.to_string(), None)?;
            Ok(ToolExecResult::Done(format!(
                "exit={:?} passed={} stdout={} stderr={}",
                outcome.exit_code, outcome.passed, outcome.stdout, outcome.stderr
            )))
        }
        other => Err(ExecutorError::Io {
            path: "<tool>".to_string(),
            reason: format!("unknown tool: {other}"),
        }),
    }
}

/// Wait for the UI to respond to a pending diff. Polls with a short
/// timeout so cancellation is respected.
pub(super) fn wait_for_response(inner: &mut RunnerInner) -> Option<DiffResponse> {
    loop {
        if inner.cancel.is_cancelled() {
            return None;
        }
        match inner.response_rx.recv_timeout(Duration::from_millis(100)) {
            Ok(resp) => return Some(resp),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return None,
        }
    }
}

/// Feed a tool result back into the conversation as a Tool role message.
pub(super) fn feed_tool_result(
    _inner: &RunnerInner,
    tool: &str,
    result: &str,
    session: &mut crate::types::ChatSession,
    on_event: &mut Box<dyn FnMut(super::LoopEvent) + Send>,
) {
    let payload = json!({ "tool": tool, "result": result }).to_string();
    session.messages.push(crate::types::ChatMessage::text(
        crate::types::Role::Tool,
        payload,
    ));
    on_event(super::LoopEvent::ToolResult {
        tool: tool.to_string(),
        result: result.to_string(),
    });
}

/// Parse tool calls from accumulated assistant text. Looks for lines that
/// contain a JSON object with a `"tool"` key.
pub(super) fn parse_tool_calls(text: &str) -> Vec<ToolCall> {
    let mut calls = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('{') {
            continue;
        }
        let value: serde_json::Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let name = match value.get("tool").and_then(|v| v.as_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        let arguments = value
            .get("arguments")
            .map(|v| v.to_string())
            .unwrap_or_else(|| json!({}).to_string());
        calls.push(ToolCall {
            id: format!("call_{}", calls.len()),
            name,
            arguments,
        });
    }
    calls
}
