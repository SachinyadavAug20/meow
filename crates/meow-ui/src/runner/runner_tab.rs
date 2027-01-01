//! A single concurrent runner tab: its own command, output, history, and
//! execution state.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, mpsc};

use gpui::ScrollHandle;

/// Maximum number of concurrent runner tabs.
pub const MAX_RUNNER_TABS: usize = 8;

/// One runner tab. Each tab owns a separate shell command, its own
/// ANSI-parsed output, its own command history, and its own in-flight
/// execution state, so tabs never clobber each other's output.
#[derive(Debug)]
pub struct RunnerTab {
    /// Stable, unique id for this tab.
    pub id: usize,
    /// User-facing tab title (defaults to the command).
    pub title: String,
    /// The shell command last run (or being typed) in this tab.
    pub command: String,
    /// ANSI-parsed output lines for this tab.
    pub output_lines: Vec<String>,
    /// Exit code of the last finished command, if any.
    pub exit_status: Option<i32>,
    /// Elapsed wall-clock ms for the in-flight / last command.
    pub elapsed_ms: u128,
    /// Recently executed commands, most recent last, for Up/Down history.
    pub history: Vec<String>,
    /// Cursor into `history`: `history.len()` means "at the end (current
    /// input)"; any lower index shows a historical command.
    pub history_idx: usize,
    /// Whether a command is currently executing in this tab.
    pub running: bool,
    /// Cancellation flag shared with the background command thread.
    pub cancel: Option<Arc<AtomicBool>>,
    /// Transmit side of the output stream (cloned into the command thread).
    pub output_tx: Option<mpsc::Sender<String>>,
    /// Receive side drained by the 25ms UI timer.
    pub output_rx: Option<mpsc::Receiver<String>>,
    /// Scroll handle for this tab's output pane.
    pub scroll: ScrollHandle,
}

impl RunnerTab {
    /// Create a fresh, idle tab with the given id and title.
    pub fn new(id: usize, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            command: String::new(),
            output_lines: Vec::new(),
            exit_status: None,
            elapsed_ms: 0,
            history: Vec::new(),
            history_idx: 0,
            running: false,
            cancel: None,
            output_tx: None,
            output_rx: None,
            scroll: ScrollHandle::new(),
        }
    }

    /// The short status text shown in the tab's status dot.
    pub fn status_text(&self) -> String {
        if self.running {
            "Running".to_string()
        } else if let Some(code) = self.exit_status {
            if code == 0 {
                "Exit 0".to_string()
            } else {
                format!("Exit {code}")
            }
        } else {
            "Idle".to_string()
        }
    }

    /// Whether this tab has any output to show.
    pub fn has_output(&self) -> bool {
        !self.output_lines.is_empty()
    }
}

impl Default for RunnerTab {
    fn default() -> Self {
        Self::new(0, "Runner")
    }
}
