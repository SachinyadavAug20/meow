//! Runner command execution and input handling, split out of
//! `runner_state.rs` to stay under the 300 LOC cap.
//!
//! Operates on the active runner tab. Each tab owns its own output, history,
//! and in-flight execution state.

use std::process::Stdio;
use std::sync::atomic::Ordering;
use std::time::Duration;

use gpui::Context;

use crate::view::EditorView;

/// Run a shell command on a background OS thread via plain
/// `std::process::Command` (zero PTY bloat) and stream stdout+stderr lines
/// into the active runner tab's output pane.
pub(crate) fn run_command(view: &mut EditorView, cmd: String, cx: &mut Context<EditorView>) {
    let cmd = cmd.trim().to_string();
    if cmd.is_empty() {
        return;
    }
    let Some(root) = view.session.workspace.root_dir.clone() else {
        return;
    };
    let Some(tab) = view.runner.active_tab_mut() else {
        return;
    };
    tab.output_lines.clear();
    tab.exit_status = None;
    tab.running = true;
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    tab.cancel = Some(cancel.clone());
    tab.output_tx = Some(tx.clone());
    tab.output_rx = Some(rx);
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
                let Some(tab) = view.runner.active_tab_mut() else {
                    return;
                };
                if let Some(rx) = &mut tab.output_rx {
                    let mut count = 0;
                    while let Ok(line) = rx.try_recv() {
                        count += 1;
                        tab.output_lines.push(line);
                        if tab.output_lines.len() > 400 {
                            let n = tab.output_lines.len();
                            tab.output_lines.drain(0..n - 400);
                        }
                    }
                    if count > 0 {
                        cx.notify();
                    }
                }
                let should_stop = tab
                    .output_lines
                    .last()
                    .map(|last| last == "Stopped" || last.starts_with("Exit "))
                    .unwrap_or(false);
                let exit_code = tab.output_lines.last().and_then(|last| {
                    last.strip_prefix("Exit ")
                        .and_then(|c| c.parse::<i32>().ok())
                });
                if should_stop {
                    tab.running = false;
                    tab.exit_status = exit_code;
                    tab.cancel = None;
                    tab.output_tx = None;
                    tab.output_rx = None;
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
            let cmd = view.runner.active_input();
            if !cmd.is_empty() {
                let Some(tab) = view.runner.active_tab() else {
                    return true;
                };
                // Append to history (avoid duplicating the last entry).
                let last = tab.history.last();
                let should_push = last != Some(&cmd);
                #[allow(clippy::collapsible_if)]
                if should_push {
                    if let Some(t) = view.runner.active_tab_mut() {
                        t.history.push(cmd.clone());
                        t.history_idx = t.history.len();
                    }
                }
                run_command(view, cmd, cx);
            }
            true
        }
        "escape" => {
            view.pop_top_focus_layer(cx);
            true
        }
        "up" => {
            let Some(tab) = view.runner.active_tab() else {
                return true;
            };
            if tab.history.is_empty() {
                return true;
            }
            let new_idx = if tab.history_idx == tab.history.len() {
                tab.history.len().saturating_sub(1)
            } else {
                tab.history_idx.saturating_sub(1)
            };
            if let Some(t) = view.runner.active_tab_mut() {
                t.history_idx = new_idx;
                t.command = t.history[new_idx].clone();
            }
            cx.notify();
            true
        }
        "down" => {
            let Some(tab) = view.runner.active_tab() else {
                return true;
            };
            if tab.history_idx == tab.history.len() {
                return true;
            }
            let history_len = tab.history.len();
            let new_idx = (tab.history_idx + 1).min(history_len);
            if let Some(t) = view.runner.active_tab_mut() {
                t.history_idx = new_idx;
                if new_idx == history_len {
                    t.command.clear();
                } else {
                    t.command = t.history[new_idx].clone();
                }
            }
            cx.notify();
            true
        }
        "backspace" => {
            if let Some(t) = view.runner.active_tab_mut() {
                t.command.pop();
            }
            cx.notify();
            true
        }
        "space" => {
            if let Some(t) = view.runner.active_tab_mut() {
                t.command.push(' ');
            }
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
                if let Some(tab) = view.runner.active_tab_mut() {
                    for c in t.chars().filter(|c| !c.is_control()) {
                        tab.command.push(c);
                    }
                }
                cx.notify();
                return true;
            }
            false
        }
        _ => false,
    }
}
