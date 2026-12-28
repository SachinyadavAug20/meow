//! `RunnerState` and Command Runner execution logic.
//!
//! The runner executes a shell command on a background OS thread (pure
//! `std::process::Command`, zero PTY bloat) and streams stdout+stderr lines
//! over an `mpsc` channel drained by a non-blocking 25ms GPUI timer.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, mpsc};

use crate::view::EditorView;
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
    /// Current bottom drawer height, clamped to [BOTTOM_DRAWER_MIN_H, BOTTOM_DRAWER_MAX_H].
    pub(crate) drawer_height: f32,
    /// Whether the drawer top-edge resizer sash is currently being dragged.
    pub(crate) dragging_drawer: bool,
    /// Screen y where the drawer drag began (for computing delta).
    pub(crate) drawer_drag_origin_y: f32,
    /// Drawer height when the drag began.
    pub(crate) drawer_drag_origin_h: f32,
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
    /// Whether a TODO scan has completed at least once (prevents re-scanning
    //  empty workspaces on every tab open).
    pub(crate) todos_scanned: bool,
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
            drawer_height: crate::tokens::BOTTOM_DRAWER_DEFAULT_H,
            dragging_drawer: false,
            drawer_drag_origin_y: 0.0,
            drawer_drag_origin_h: 0.0,
            output_lines: Vec::new(),
            exit_code: None,
            cancel: None,
            output_tx: None,
            output_rx: None,
            scroll: gpui::ScrollHandle::new(),
            todos: Vec::new(),
            todos_loading: false,
            todos_scanned: false,
            todos_rx: None,
        }
    }
}

impl Default for RunnerState {
    fn default() -> Self {
        Self::new()
    }
}

/// Bottom drawer tab label and counts.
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

    /// Whether any open buffer has LSP diagnostics.
    pub(crate) fn has_errors(view: &EditorView) -> bool {
        view.session.workspace.buffers.iter().any(|buf| {
            buf.path
                .as_ref()
                .is_some_and(|p| !view.session.lsp_state.diagnostics_for(p).is_empty())
        })
    }
}
