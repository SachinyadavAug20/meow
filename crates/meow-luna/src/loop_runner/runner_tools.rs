//! Tool dispatch helpers for [`RunnerInner`](crate::loop_runner::runner_inner::RunnerInner).

use crate::control::plan_graph::PlanNode;
use crate::loop_runner::runner::{AGENT_ID, DiffResponse};
use crate::loop_runner::runner_inner::RunnerInner;
use crate::redaction::redact_secrets as redact_secrets_tool;
use crate::tools::{
    ExecutorError, ExecutorResult, PendingDiff, PolicyDecision, ProposeFileEditArgs, ReadFileArgs,
    VerificationOutcome, list_dir, propose_file_edit, run_verification, search_workspace,
    validate_verification_command,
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
            if cmd.trim().is_empty() {
                return Err(ExecutorError::Io {
                    path: "<tool>".to_string(),
                    reason: "empty verification command".to_string(),
                });
            }
            // Safety policy: block destructive verification commands before
            // any shell is ever spawned.
            match validate_verification_command(cmd) {
                PolicyDecision::Deny(reason) => {
                    return Err(ExecutorError::Io {
                        path: "<tool>".to_string(),
                        reason: format!("Blocked by ToolPolicy: {reason}"),
                    });
                }
                PolicyDecision::Allow => {}
            }
            // Honor the model-supplied timeout (clamped 1..=300 inside
            // run_verification); default 120s when omitted.
            let timeout_secs = args.get("timeout_secs").and_then(|v| v.as_u64());
            let outcome: VerificationOutcome = run_verification(
                &inner.executor,
                cmd.to_string(),
                timeout_secs,
                inner.cancel.clone(),
            )?;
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
///
/// Secrets are redacted from `read_file`, `search_workspace`, and
/// `run_verification` outputs before they are fed back to the remote LLM or
/// persisted, so leaked API keys never leave the machine.
pub(super) fn feed_tool_result(
    _inner: &RunnerInner,
    tool: &str,
    result: &str,
    session: &mut crate::types::ChatSession,
    on_event: &mut Box<dyn FnMut(super::LoopEvent) + Send>,
) {
    let redacted = matches!(tool, "read_file" | "search_workspace" | "run_verification");
    let (sanitized, _redacted_count) = if redacted {
        redact_secrets_tool(result)
    } else {
        (result.to_string(), 0)
    };
    let payload = json!({ "tool": tool, "result": sanitized }).to_string();
    session.messages.push(crate::types::ChatMessage::text(
        crate::types::Role::Tool,
        payload,
    ));
    on_event(super::LoopEvent::ToolResult {
        tool: tool.to_string(),
        result: sanitized,
    });
}

/// The exact set of tool names the model is allowed to call.
const VALID_TOOLS: &[&str] = &[
    "read_file",
    "list_dir",
    "search_workspace",
    "propose_file_edit",
    "run_verification",
];

/// Parse tool calls from accumulated assistant text.
///
/// Only accepts lines that parse as a JSON object containing `"tool"` matching
/// one of the 5 exact tool names AND `"arguments"` as a JSON object. Lines
/// inside fenced code blocks (```) are ignored, as are schema descriptions
/// echoed from the system prompt.
///
/// Returns the valid calls plus a list of concise schema errors for
/// tool-like JSON lines that failed to parse, so the loop can feed them back
/// to the model.
pub(super) fn parse_tool_calls(text: &str) -> (Vec<ToolCall>, Vec<String>) {
    let mut calls: Vec<ToolCall> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut in_code_block = false;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        // Track fenced code blocks so we ignore JSON inside them.
        if trimmed.starts_with("```") {
            in_code_block = !in_code_block;
            continue;
        }
        if in_code_block || !trimmed.starts_with('{') {
            continue;
        }
        let value: serde_json::Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("line {idx}: invalid JSON tool call ({e})"));
                continue;
            }
        };
        let Some(name) = value.get("tool").and_then(|v| v.as_str()) else {
            errors.push(format!("line {idx}: JSON object missing \"tool\" field"));
            continue;
        };
        if !VALID_TOOLS.contains(&name) {
            continue;
        }
        // `arguments` must be a JSON object.
        let arguments = match value.get("arguments") {
            Some(v) if v.is_object() => v.to_string(),
            _ => {
                errors.push(format!(
                    "line {idx}: \"arguments\" must be a JSON object for tool {name}"
                ));
                continue;
            }
        };
        calls.push(ToolCall {
            id: format!("call_{}", calls.len()),
            name: name.to_string(),
            arguments,
        });
    }
    (calls, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tool_calls_accepts_valid_tool_json_lines() {
        let text = "{\"tool\": \"read_file\", \"arguments\": {\"path\": \"src/main.rs\"}}\n";
        let (calls, errors) = parse_tool_calls(text);
        assert_eq!(calls.len(), 1);
        assert!(errors.is_empty());
        assert_eq!(calls[0].name, "read_file");
        assert_eq!(calls[0].arguments, r#"{"path":"src/main.rs"}"#);
    }

    #[test]
    fn parse_tool_calls_rejects_unknown_tool_names() {
        let text = "{\"tool\": \"unknown_tool\", \"arguments\": {}}\n";
        let (calls, errors) = parse_tool_calls(text);
        assert!(calls.is_empty());
        assert!(errors.is_empty());
    }

    #[test]
    fn parse_tool_calls_ignores_json_inside_fenced_code_blocks() {
        let text = "```\n{\"tool\": \"read_file\", \"arguments\": {\"path\": \"secret.txt\"}}\n```\n{\"tool\": \"list_dir\", \"arguments\": {\"path\": \".\"}}\n";
        let (calls, errors) = parse_tool_calls(text);
        assert_eq!(calls.len(), 1);
        assert!(errors.is_empty());
        assert_eq!(calls[0].name, "list_dir");
    }

    #[test]
    fn parse_tool_calls_requires_arguments_object() {
        // Missing arguments entirely
        let text = "{\"tool\": \"read_file\"}\n";
        let (calls, errors) = parse_tool_calls(text);
        assert!(calls.is_empty());
        assert!(!errors.is_empty());

        // Arguments is a string, not an object
        let text = "{\"tool\": \"read_file\", \"arguments\": \"not an object\"}\n";
        let (calls, errors) = parse_tool_calls(text);
        assert!(calls.is_empty());
        assert!(!errors.is_empty());
    }

    #[test]
    fn parse_tool_calls_ignores_non_json_lines() {
        let text = "Some explanatory text\n{\"tool\": \"read_file\", \"arguments\": {\"path\": \"a.txt\"}}\nMore text\n";
        let (calls, errors) = parse_tool_calls(text);
        assert_eq!(calls.len(), 1);
        assert!(errors.is_empty());
        assert_eq!(calls[0].name, "read_file");
    }
}
