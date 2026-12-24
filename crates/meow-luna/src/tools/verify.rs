//! Verification command execution with timeout and cancellation.

use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::tools::policy::validate_verification_command;
use crate::tools::types::{ExecutorError, ExecutorResult, ToolExecutor, VerificationOutcome};
use crate::types::CancelToken;

/// Run a verification command on a background thread with a hard timeout
/// and `CancelToken`. Returns exit code + capped stdout/stderr.
///
/// The command is gated through [`validate_verification_command`] so that
/// ALL callers (control_flow.rs, runner_tools.rs) are subject to the same
/// allowlist/denylist policy before any process is spawned.
pub fn run_verification(
    executor: &ToolExecutor,
    cmd: String,
    timeout_secs: Option<u64>,
) -> ExecutorResult<VerificationOutcome> {
    // Gate every caller through the safety policy before spawning anything.
    if !matches!(
        validate_verification_command(&cmd),
        crate::tools::policy::PolicyDecision::Allow
    ) {
        return Ok(VerificationOutcome {
            exit_code: None,
            stdout: String::new(),
            stderr: "command blocked by verification policy".to_string(),
            passed: false,
            timed_out: false,
        });
    }
    let (tx, rx) = mpsc::channel();
    let timeout = timeout_secs
        .map(Duration::from_secs)
        .unwrap_or(crate::tools::types::DEFAULT_VERIFY_TIMEOUT);

    let cancel = CancelToken::new();
    let cancel_for_thread = cancel.clone();

    let root = executor.root_path().clone();

    let handle = thread::spawn(move || {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        if parts.is_empty() {
            let _ = tx.send(VerificationOutcome {
                exit_code: Some(1),
                stdout: String::new(),
                stderr: "empty verification command".to_string(),
                passed: false,
                timed_out: false,
            });
            return;
        }

        match Command::new(parts[0])
            .args(&parts[1..])
            .current_dir(&root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(mut child) => {
                let start = Instant::now();
                loop {
                    if cancel_for_thread.is_cancelled() {
                        let _ = child.kill();
                        let _ = tx.send(VerificationOutcome {
                            exit_code: None,
                            stdout: String::new(),
                            stderr: "verification cancelled".to_string(),
                            passed: false,
                            timed_out: true,
                        });
                        return;
                    }
                    match child.try_wait() {
                        Ok(Some(status)) => {
                            let output =
                                child
                                    .wait_with_output()
                                    .unwrap_or_else(|_| std::process::Output {
                                        status,
                                        stdout: Vec::new(),
                                        stderr: Vec::new(),
                                    });
                            let passed = status.success();
                            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                            let _ = tx.send(VerificationOutcome {
                                exit_code: status.code(),
                                stdout: cap_string(stdout, 64 * 1024),
                                stderr: cap_string(stderr, 64 * 1024),
                                passed,
                                timed_out: false,
                            });
                            return;
                        }
                        Ok(None) => {
                            if start.elapsed() >= timeout {
                                let _ = child.kill();
                                let _ = tx.send(VerificationOutcome {
                                    exit_code: None,
                                    stdout: String::new(),
                                    stderr: "verification timed out".to_string(),
                                    passed: false,
                                    timed_out: true,
                                });
                                return;
                            }
                            thread::sleep(Duration::from_millis(50));
                        }
                        Err(e) => {
                            let _ = tx.send(VerificationOutcome {
                                exit_code: None,
                                stdout: String::new(),
                                stderr: format!("failed to wait: {e}"),
                                passed: false,
                                timed_out: false,
                            });
                            return;
                        }
                    }
                }
            }
            Err(e) => {
                let _ = tx.send(VerificationOutcome {
                    exit_code: None,
                    stdout: String::new(),
                    stderr: format!("failed to spawn: {e}"),
                    passed: false,
                    timed_out: false,
                });
            }
        }
    });

    match rx.recv_timeout(timeout + Duration::from_secs(5)) {
        Ok(outcome) => {
            let _ = handle.join();
            Ok(outcome)
        }
        Err(_) => {
            cancel.cancel();
            let _ = handle.join();
            Err(ExecutorError::CommandTimedOut)
        }
    }
}

/// Cap a string to `max` bytes, appending a notice if truncated.
fn cap_string(s: String, max: usize) -> String {
    if s.len() <= max {
        return s;
    }
    let truncated = String::from_utf8_lossy(&s.as_bytes()[..max]).to_string();
    format!("{truncated}\n... (output capped at {max} bytes) ...")
}
