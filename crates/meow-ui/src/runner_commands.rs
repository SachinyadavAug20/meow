//! Runner command execution and input handling, split out of
//! `runner_state.rs` to stay under the 300 LOC cap.

use std::process::Stdio;
use std::sync::atomic::Ordering;
use std::time::Duration;

use gpui::Context;

use crate::view::EditorView;

/// Run a shell command on a background OS thread via plain
/// `std::process::Command` (zero PTY bloat) and stream stdout+stderr lines
/// into the runner output pane.
pub(crate) fn run_command(view: &mut EditorView, cmd: String, cx: &mut Context<EditorView>) {
    let cmd = cmd.trim().to_string();
    if cmd.is_empty() {
        return;
    }
    let Some(root) = view.session.workspace.root_dir.clone() else {
        return;
    };
    let runner = &mut view.runner;
    runner.output_lines.clear();
    runner.exit_code = None;
    runner.running = true;
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    runner.cancel = Some(cancel.clone());
    runner.output_tx = Some(tx.clone());
    runner.output_rx = Some(rx);
    let cmd_owned = cmd.clone();
    let cancel_main = cancel.clone();
    let tx_main = tx.clone();
    std::thread::spawn(move || {
        let shell = if cfg!(windows) { "cmd" } else { "sh" };
        let flag = if cfg!(windows) { "/C" } else { "-c" };
        let mut child = match std::process::Command::new(shell)
            .arg(flag)
            .arg(&cmd_owned)
            .current_dir(&root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                let _ = tx_main.send(format!("ERROR: {e}"));
                let _ = tx_main.send("Exit 1".to_string());
                return;
            }
        };
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let tx_out = tx.clone();
        let cancel_out = cancel_main.clone();
        let _out = std::thread::spawn(move || {
            if let Some(out) = stdout {
                use std::io::BufRead;
                for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                    if cancel_out.load(Ordering::Relaxed) {
                        break;
                    }
                    let _ = tx_out.send(line);
                }
            }
        });
        let tx_err = tx.clone();
        let cancel_err = cancel_main.clone();
        let _err = std::thread::spawn(move || {
            if let Some(err) = stderr {
                use std::io::BufRead;
                for line in std::io::BufReader::new(err).lines().map_while(Result::ok) {
                    if cancel_err.load(Ordering::Relaxed) {
                        break;
                    }
                    let _ = tx_err.send(line);
                }
            }
        });
        let status = child.wait();
        let _ = _out.join();
        let _ = _err.join();
        let code = status.ok().and_then(|s| s.code()).unwrap_or(-1);
        if cancel_main.load(Ordering::Relaxed) {
            let _ = tx.send("Stopped".to_string());
        } else {
            let _ = tx.send(format!("Exit {code}"));
        }
    });
    cx.spawn(async move |_this, cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(25))
                .await;
            let view = match _this.upgrade() {
                Some(v) => v,
                None => return,
            };
            let mut stopped = false;
            view.update(cx, |view, cx| {
                let runner = &mut view.runner;
                if let Some(rx) = &mut runner.output_rx {
                    let mut count = 0;
                    while let Ok(line) = rx.try_recv() {
                        count += 1;
                        runner.output_lines.push(line);
                        if runner.output_lines.len() > 400 {
                            let n = runner.output_lines.len();
                            runner.output_lines.drain(0..n - 400);
                        }
                    }
                    if count > 0 {
                        cx.notify();
                    }
                }
                let should_stop = runner
                    .output_lines
                    .last()
                    .map(|last| last == "Stopped" || last.starts_with("Exit "))
                    .unwrap_or(false);
                let exit_code = runner.output_lines.last().and_then(|last| {
                    last.strip_prefix("Exit ")
                        .and_then(|c| c.parse::<i32>().ok())
                });
                if should_stop {
                    runner.running = false;
                    runner.exit_code = exit_code;
                    runner.cancel = None;
                    runner.output_tx = None;
                    runner.output_rx = None;
                    stopped = true;
                }
                if stopped {
                    cx.notify();
                }
            })
            .ok();
            if stopped {
                return;
            }
        }
    })
    .detach();
}

/// Handle keyboard input for the runner command input while the drawer is
/// open: Enter runs, Backspace deletes, printable chars type, Esc closes.
pub(crate) fn handle_runner_input(
    view: &mut EditorView,
    keystroke: &gpui::Keystroke,
    cx: &mut Context<EditorView>,
) -> bool {
    let key = keystroke.key.as_str();
    match key {
        "enter" => {
            let cmd = view.runner.input.trim().to_string();
            if !cmd.is_empty() {
                // Append to history (avoid duplicating the last entry).
                let last = view.runner.history.last();
                if last.map(|l| l != &cmd).unwrap_or(true) {
                    view.runner.history.push(cmd.clone());
                }
                view.runner.history_idx = view.runner.history.len();
                run_command(view, cmd, cx);
            }
            true
        }
        "escape" => {
            view.pop_top_focus_layer(cx);
            true
        }
        "up" => {
            if view.runner.history.is_empty() {
                return true;
            }
            // First `Up` from the end moves to the last history entry.
            if view.runner.history_idx == view.runner.history.len() {
                view.runner.history_idx = view.runner.history.len().saturating_sub(1);
            } else {
                view.runner.history_idx = view.runner.history_idx.saturating_sub(1);
            }
            view.runner.input = view.runner.history[view.runner.history_idx].clone();
            cx.notify();
            true
        }
        "down" => {
            if view.runner.history_idx == view.runner.history.len() {
                return true;
            }
            view.runner.history_idx = (view.runner.history_idx + 1).min(view.runner.history.len());
            if view.runner.history_idx == view.runner.history.len() {
                view.runner.input.clear();
            } else {
                view.runner.input = view.runner.history[view.runner.history_idx].clone();
            }
            cx.notify();
            true
        }
        "backspace" => {
            view.runner.input.pop();
            cx.notify();
            true
        }
        "space" => {
            view.runner.input.push(' ');
            cx.notify();
            true
        }
        _ if !keystroke.modifiers.control && !keystroke.modifiers.alt => {
            let text = keystroke
                .key_char
                .as_deref()
                .filter(|s| !s.is_empty())
                .or_else(|| (key.chars().count() == 1).then_some(key));
            if let Some(t) = text {
                for c in t.chars().filter(|c| !c.is_control()) {
                    view.runner.input.push(c);
                }
                cx.notify();
                return true;
            }
            false
        }
        _ => false,
    }
}
