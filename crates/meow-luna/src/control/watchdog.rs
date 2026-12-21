//! Deterministic Anti-Slop Watchdog.
//!
//! Runs pure-Rust checks on every proposed file diff BEFORE it is applied to
//! disk, and verifies each plan node with a deterministic command.
//!
//! Pure `std` + `std::process::Command`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

use crate::control::control_error::ControlError;
use crate::control::plan_graph::PlanGraph;
use crate::control::watchdog_checks::{
    EditTrace, check_churn, check_loc, check_scope, check_slop, verification_passed_for,
};

/// Outcome of running the watchdog on a proposed file write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchdogVerdict {
    /// The edit passes all deterministic checks and may be applied.
    Accept,
    /// The edit is rejected with the given control error.
    Reject(ControlError),
}

/// Result of a verification command run on a background thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationResult {
    pub node_id: String,
    pub exit_code: Option<i32>,
    pub stderr: String,
    pub passed: bool,
}

/// The watchdog owns the deterministic checks and pending verification state.
pub struct Watchdog {
    traces: HashMap<String, EditTrace>,
    /// In-flight verification receivers keyed by node id.
    pending_rx: HashMap<String, mpsc::Receiver<VerificationResult>>,
    /// Completed verification results keyed by node id.
    pending_verification: HashMap<String, VerificationResult>,
}

impl Default for Watchdog {
    fn default() -> Self {
        Self::new()
    }
}

impl Watchdog {
    /// Construct a new watchdog.
    pub fn new() -> Self {
        Self {
            traces: HashMap::new(),
            pending_rx: HashMap::new(),
            pending_verification: HashMap::new(),
        }
    }

    // -----------------------------------------------------------------------
    // e. Command Verifier
    // -----------------------------------------------------------------------

    /// Run `cmd` on a background thread and deliver the result via `tx`.
    #[expect(unused_mut, reason = "wait_with_output requires &mut self")]
    fn run_verification(cmd: &str, node_id: String, tx: mpsc::Sender<VerificationResult>) {
        let cmd = cmd.to_string();
        thread::spawn(move || {
            let parts: Vec<&str> = cmd.split_whitespace().collect();
            let result = if parts.is_empty() {
                VerificationResult {
                    node_id,
                    exit_code: Some(1),
                    stderr: "empty verification command".to_string(),
                    passed: false,
                }
            } else {
                match Command::new(parts[0])
                    .args(&parts[1..])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                {
                    Ok(mut child) => match child.wait_with_output() {
                        Ok(output) => {
                            let passed = output.status.success();
                            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                            VerificationResult {
                                node_id,
                                exit_code: output.status.code(),
                                stderr,
                                passed,
                            }
                        }
                        Err(e) => VerificationResult {
                            node_id,
                            exit_code: None,
                            stderr: format!("failed to wait on command: {e}"),
                            passed: false,
                        },
                    },
                    Err(e) => VerificationResult {
                        node_id,
                        exit_code: None,
                        stderr: format!("failed to spawn command: {e}"),
                        passed: false,
                    },
                }
            };
            let _ = tx.send(result);
        });
    }

    /// Kick off the node's verification command on a background thread.
    /// Nodes without a `verification_cmd` pass trivially.
    pub fn start_verification(&mut self, node_id: &str, graph: &PlanGraph) {
        let node = match graph.nodes.iter().find(|n| n.id == node_id) {
            Some(n) => n,
            None => return,
        };
        let Some(cmd) = &node.verification_cmd else {
            self.pending_verification.insert(
                node_id.to_string(),
                VerificationResult {
                    node_id: node_id.to_string(),
                    exit_code: Some(0),
                    stderr: String::new(),
                    passed: true,
                },
            );
            return;
        };
        let (tx, rx) = mpsc::channel();
        Self::run_verification(cmd, node_id.to_string(), tx);
        self.pending_rx.insert(node_id.to_string(), rx);
    }

    /// Poll a completed verification result for `node_id`, if any. On pass,
    /// resets the churn counter for the node's allowed paths.
    pub fn take_verification(
        &mut self,
        node_id: &str,
        graph: &PlanGraph,
    ) -> Option<VerificationResult> {
        // First, try to collect from any in-flight receiver.
        let received = self
            .pending_rx
            .get_mut(node_id)
            .and_then(|rx| rx.try_recv().ok());
        if let Some(result) = received {
            let passed = result.passed;
            self.pending_verification
                .insert(node_id.to_string(), result.clone());
            self.pending_rx.remove(node_id);
            if let Some(node) = graph.nodes.iter().find(|n| n.id == node_id)
                && passed
            {
                verification_passed_for(&mut self.traces, node);
            }
            return Some(result);
        }
        // Otherwise return a previously stored result (and reset churn on pass).
        if let Some(r) = self.pending_verification.remove(node_id) {
            if let Some(node) = graph.nodes.iter().find(|n| n.id == node_id)
                && r.passed
            {
                verification_passed_for(&mut self.traces, node);
            }
            return Some(r);
        }
        None
    }

    // -----------------------------------------------------------------------
    // Public entrypoint
    // -----------------------------------------------------------------------

    /// Run every deterministic check on a proposed file write for `node_id`.
    ///
    /// `content` is the proposed new file body. Returns `WatchdogVerdict::Accept`
    /// only if scope, LOC, slop, and churn checks all pass.
    pub fn check_edit(
        &mut self,
        node_id: &str,
        graph: &PlanGraph,
        path: &str,
        content: &str,
    ) -> WatchdogVerdict {
        let node = match graph.nodes.iter().find(|n| n.id == node_id) {
            Some(n) => n,
            None => {
                return WatchdogVerdict::Reject(ControlError::NodeNotFound {
                    node_id: node_id.to_string(),
                });
            }
        };

        if let Err(e) = check_scope(node, path) {
            return WatchdogVerdict::Reject(e);
        }
        if let Err(e) = check_loc(path, content) {
            return WatchdogVerdict::Reject(e);
        }
        if let Err(e) = check_slop(path, content) {
            return WatchdogVerdict::Reject(e);
        }
        if let Err(e) = check_churn(&mut self.traces, path, content) {
            return WatchdogVerdict::Reject(e);
        }

        WatchdogVerdict::Accept
    }
}
