//! `RunnerState` and Command Runner execution logic.
//!
//! The runner executes a shell command on a background OS thread (pure
//! `std::process::Command`, zero PTY bloat) and streams stdout+stderr lines
//! over an `mpsc` channel drained by a non-blocking 25ms GPUI timer.

use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use gpui::prelude::*;

use crate::view::EditorView;
use meow_engine::lsp_diagnostics::DiagnosticSeverity;
use meow_engine::todo_scanner::TodoItem;

/// Which tab of the bottom drawer is currently shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BottomDrawerTab {
    #[default]
    Runner,
    Problems,
    Todos,
}

/// State for the bottom Command Runner drawer (`Ctrl+\``).
pub(crate) struct RunnerState {
    /// Whether the drawer is open.
    pub(crate) open: bool,
    /// Active bottom-drawer tab: Runner (shell output) or Problems (LSP diagnostics).
    pub(crate) tab: BottomDrawerTab,
    /// Current command line input.
    pub(crate) input: String,
    /// Whether the command input has focus (can type into it).
    pub(crate) focused_input: bool,
    /// Whether a command is currently executing.
    pub(crate) running: bool,
    /// Ring-capped output lines (max 400).
    pub(crate) output_lines: Vec<String>,
    /// Exit code of the last finished command, if any.
    pub(crate) exit_code: Option<i32>,
    /// Cancellation flag shared with the background command thread.
    pub(crate) cancel: Option<Arc<AtomicBool>>,
    /// Transmit side of the output stream (cloned into the command thread).
    pub(crate) output_tx: Option<mpsc::Sender<String>>,
    /// Receive side drained by the 25ms UI timer.
    pub(crate) output_rx: Option<mpsc::Receiver<String>>,
    /// Scroll handle for the output pane.
    pub(crate) scroll: gpui::ScrollHandle,
    /// Workspace TODOs (TODO/FIXME/HACK/BUG) collected by the background
    /// scanner.
    pub(crate) todos: Vec<TodoItem>,
    /// Whether a TODO scan is currently in flight.
    pub(crate) todos_loading: bool,
    /// Receive side of the background TODO scan, drained by the 25ms timer.
    pub(crate) todos_rx: Option<std::sync::mpsc::Receiver<Vec<TodoItem>>>,
}

impl RunnerState {
    pub(crate) fn new() -> Self {
        Self {
            open: false,
            tab: BottomDrawerTab::default(),
            input: String::new(),
            focused_input: false,
            running: false,
            output_lines: Vec::new(),
            exit_code: None,
            cancel: None,
            output_tx: None,
            output_rx: None,
            scroll: gpui::ScrollHandle::new(),
            todos: Vec::new(),
            todos_loading: false,
            todos_rx: None,
        }
    }
}

impl Default for RunnerState {
    fn default() -> Self {
        Self::new()
    }
}

/// Run `cmd` in `workspace.root()` on a background OS thread, streaming
/// stdout+stderr into `runner.output_lines` via a 25ms timer drain.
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
    let (tx, rx) = mpsc::channel::<String>();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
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
                run_command(view, cmd, cx);
            }
            true
        }
        "escape" => {
            view.runner.open = false;
            view.runner.input.clear();
            cx.notify();
            true
        }
        "backspace" => {
            view.runner.input.pop();
            cx.notify();
            true
        }
        key if key.chars().count() == 1 => {
            view.runner.input.push_str(key);
            cx.notify();
            true
        }
        _ => false,
    }
}

// Tab label / diagnostic helpers for `BottomDrawerTab`.
impl BottomDrawerTab {
    /// Label shown on the tab button.
    pub(crate) fn label(self) -> &'static str {
        match self {
            BottomDrawerTab::Runner => "Runner",
            BottomDrawerTab::Problems => "Problems",
            BottomDrawerTab::Todos => "TODOs",
        }
    }

    /// Total active diagnostics across open buffers, used for the tab badge.
    pub(crate) fn diagnostic_count(view: &EditorView) -> usize {
        view.session
            .workspace
            .buffers
            .iter()
            .filter_map(|buf| buf.path.clone())
            .map(|path| view.session.lsp_state.diagnostics_for(&path).len())
            .sum()
    }

    /// Number of collected workspace TODOs, used for the TODOs tab badge.
    pub(crate) fn todo_count(view: &EditorView) -> usize {
        view.runner.todos.len()
    }

    /// Whether any open buffer has an Error severity diagnostic.
    pub(crate) fn has_errors(view: &EditorView) -> bool {
        view.session
            .workspace
            .buffers
            .iter()
            .filter_map(|buf| buf.path.clone())
            .any(|path| {
                view.session
                    .lsp_state
                    .diagnostics_for(&path)
                    .iter()
                    .any(|d| d.severity == DiagnosticSeverity::Error)
            })
    }
}
