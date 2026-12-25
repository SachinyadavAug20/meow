//! Verification command execution with timeout and cancellation.

use std::io::Read;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::tools::policy::shell_split;
use crate::tools::policy::validate_verification_command;
use crate::tools::types::{ExecutorError, ExecutorResult, ToolExecutor, VerificationOutcome};
use crate::types::CancelToken;

/// Max bytes captured from each of stdout/stderr per verification run (avoids
/// the 64 KB OS pipe deadlock where a child blocks writing while the parent
/// waits for it to exit).
const CAPTURE_CAP: usize = 256 * 1024;

/// Run a verification command on a background thread with a hard timeout
/// and `CancelToken`. Returns exit code + capped stdout/stderr.
///
/// The command is gated through [`validate_verification_command`] so that
/// ALL callers (control_flow.rs, runner_tools.rs) are subject to the same
/// allowlist/denylist policy before any process is spawned.
///
/// `cancel` is the caller's cancellation token: clicking Stop aborts the run
/// within a few seconds (on Unix the whole process group is killed so child
/// test runners don't linger). `timeout_secs` is the model-supplied timeout,
/// clamped to [1, 300] seconds.
pub fn run_verification(
    executor: &ToolExecutor,
    cmd: String,
    timeout_secs: Option<u64>,
    cancel: CancelToken,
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
    let timeout = timeout_secs
        .map(Duration::from_secs)
        .unwrap_or(crate::tools::types::DEFAULT_VERIFY_TIMEOUT)
        .clamp(Duration::from_secs(1), Duration::from_secs(300));

    let (tx, rx) = mpsc::channel();
    let cancel_for_thread = cancel.clone();
    let root = executor.root_path().clone();

    let handle = thread::spawn(move || {
        let parts: Vec<String> = shell_split(&cmd);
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

        let mut command = Command::new(&parts[0]);
        command.args(parts.iter().skip(1).map(|s| s.as_str()));
        command.current_dir(&root);
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());
        // On Unix, spawn in its own process group so we can kill the entire
        // group (child test runners included) on cancel/timeout.
        #[cfg(unix)]
        command.process_group(0);

        let mut child = match command.spawn() {
            Ok(c) => c,
            Err(e) => {
                let _ = tx.send(VerificationOutcome {
                    exit_code: None,
                    stdout: String::new(),
                    stderr: format!("failed to spawn: {e}"),
                    passed: false,
                    timed_out: false,
                });
                return;
            }
        };

        // Drain stdout and stderr concurrently on dedicated threads so a
        // child producing >64 KB of output can never deadlock the OS pipe
        // buffer while we wait for it to exit.
        let mut stdout = child.stdout.take().expect("stdout piped");
        let mut stderr = child.stderr.take().expect("stderr piped");
        let (out_tx, out_rx) = mpsc::channel();
        let (err_tx, err_rx) = mpsc::channel();
        let _ = thread::spawn(move || {
            let _ = out_tx.send(read_limited(&mut stdout, CAPTURE_CAP));
        });
        let _ = thread::spawn(move || {
            let _ = err_tx.send(read_limited(&mut stderr, CAPTURE_CAP));
        });

        let start = Instant::now();
        let status = loop {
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
                Ok(Some(s)) => break s,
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
        };
        let exit_code = status.code();
        let passed = status.success();

        // Drain threads have the child's full (capped) output now.
        let stdout = out_rx.recv().unwrap_or_default();
        let stderr = err_rx.recv().unwrap_or_default();

        let _ = tx.send(VerificationOutcome {
            exit_code,
            stdout: cap_string(stdout, CAPTURE_CAP),
            stderr: cap_string(stderr, CAPTURE_CAP),
            passed,
            timed_out: false,
        });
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

/// Read at most `max` bytes from `reader`, bounding memory usage.
fn read_limited(reader: &mut dyn Read, max: usize) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    while buf.len() < max {
        match reader.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                let take = n.min(max - buf.len());
                buf.extend_from_slice(&tmp[..take]);
                if take < n {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    String::from_utf8_lossy(&buf).to_string()
}

/// Cap a string to `max` bytes, appending a notice if truncated.
fn cap_string(s: String, max: usize) -> String {
    if s.len() <= max {
        return s;
    }
    let truncated = String::from_utf8_lossy(&s.as_bytes()[..max]).to_string();
    format!("{truncated}\n... (output capped at {max} bytes) ...")
}
