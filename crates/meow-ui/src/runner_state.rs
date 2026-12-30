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
    /// Recently executed commands, most recent last, for Up/Down history
    /// navigation in the runner input.
    pub(crate) history: Vec<String>,
    /// Cursor into `history` while navigating: `history.len()` means "at the
    /// end (current input)"; any lower index shows a historical command.
    pub(crate) history_idx: usize,
    /// Discovered project tasks (Cargo.toml / package.json / Makefile /
    /// pyproject.toml), populated lazily when the Tasks dropdown opens.
    pub(crate) tasks: Vec<meow_engine::tasks::DiscoveredTask>,
    /// Whether the Tasks dropdown is open.
    pub(crate) tasks_open: bool,
    /// Selected index within the Tasks dropdown.
    pub(crate) tasks_selected: usize,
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
            history: Vec::new(),
            history_idx: 0,
            tasks: Vec::new(),
            tasks_open: false,
            tasks_selected: 0,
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

/// Parse a compiler-style diagnostic link `path:line[:col]` from an output
/// line, returning `(path, line, col)` where `col` is `None` when absent.
///
/// Only matches when the path has a file extension (so bare `foo:10` is not a
/// link) and the line/column are non-negative integers. Works for Unix and
/// Windows paths and is UTF-8 safe.
#[allow(dead_code)]
pub(crate) fn parse_output_link(line: &str) -> Option<(String, usize, Option<usize>)> {
    // Scan colons left to right. A colon begins a link when what follows is a
    // non-negative integer line number, optionally followed by `:col`. The
    // first such colon whose preceding path has a file extension wins.
    let mut colon_search = 0;
    while let Some(colon) = line[colon_search..].find(':') {
        let abs_colon = colon_search + colon;
        let after = &line[abs_colon + 1..];
        let digit_end = after.chars().take_while(|c| c.is_ascii_digit()).count();
        if digit_end == 0 {
            colon_search = abs_colon + 1;
            continue;
        }
        let line_no: usize = after[..digit_end].parse().ok()?;
        let rest = &after[digit_end..];
        let col = if let Some(after_colon) = rest.strip_prefix(':') {
            let col_digit_end = after_colon
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .count();
            if col_digit_end == 0 {
                // A colon after the line number without a column number is not
                // a valid link; keep scanning.
                colon_search = abs_colon + 1;
                continue;
            }
            Some(after_colon[..col_digit_end].parse().ok()?)
        } else {
            None
        };
        let path = &line[..abs_colon];
        if has_file_extension(path) {
            return Some((path.to_string(), line_no, col));
        }
        colon_search = abs_colon + 1;
    }
    None
}

/// Whether `path` has a file extension (a `.` after the last path separator).
#[allow(dead_code, clippy::manual_pattern_char_comparison)]
fn has_file_extension(path: &str) -> bool {
    let name = path
        .rsplit(|c| c == '/' || c == '\\')
        .next()
        .unwrap_or(path);
    name.contains('.') && !name.starts_with('.') && name != "."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_output_link_unix_line_only() {
        assert_eq!(
            parse_output_link("src/main.rs:10"),
            Some(("src/main.rs".to_string(), 10, None))
        );
    }

    #[test]
    fn parse_output_link_unix_line_and_col() {
        assert_eq!(
            parse_output_link("crates/meow-ui/src/runner_state.rs:42:7"),
            Some((
                "crates/meow-ui/src/runner_state.rs".to_string(),
                42,
                Some(7),
            ))
        );
    }

    #[test]
    fn parse_output_link_zero_line() {
        assert_eq!(
            parse_output_link("main.rs:0"),
            Some(("main.rs".to_string(), 0, None))
        );
    }

    #[test]
    fn parse_output_link_windows() {
        assert_eq!(
            parse_output_link(r#"C:\Users\foo\bar.rs:10"#),
            Some((r#"C:\Users\foo\bar.rs"#.to_string(), 10, None))
        );
        assert_eq!(
            parse_output_link(r#"C:/foo/bar.rs:3:4"#),
            Some(("C:/foo/bar.rs".to_string(), 3, Some(4)))
        );
    }

    #[test]
    fn parse_output_link_utf8() {
        assert_eq!(
            parse_output_link("src/ファイル.rs:10"),
            Some(("src/ファイル.rs".to_string(), 10, None))
        );
    }

    #[test]
    fn parse_output_link_rejects_no_extension() {
        assert!(parse_output_link("foo:10").is_none());
        assert!(parse_output_link("foo:10:5").is_none());
        assert!(parse_output_link(".bashrc:10").is_none());
    }

    #[test]
    fn parse_output_link_rejects_invalid_digits() {
        assert!(parse_output_link("foo.bar:10:abc").is_none());
        assert!(parse_output_link("foo.bar:abc").is_none());
    }

    #[test]
    fn parse_output_link_rejects_non_links() {
        assert!(parse_output_link("no link here").is_none());
        assert!(parse_output_link("").is_none());
        assert!(parse_output_link("version:1.0.0").is_none());
    }

    #[test]
    fn parse_output_link_trailing_text() {
        // Compiler diagnostics often have more text after the link.
        assert_eq!(
            parse_output_link("src/lib.rs:10:5: error: unused variable"),
            Some(("src/lib.rs".to_string(), 10, Some(5)))
        );
        assert_eq!(
            parse_output_link("src/lib.rs:10 warning: unused"),
            Some(("src/lib.rs".to_string(), 10, None))
        );
    }
}
