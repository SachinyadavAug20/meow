//! `RunnerState` and Command Runner multi-tab execution logic.
//!
//! The runner holds up to `MAX_RUNNER_TABS` concurrent tabs. Each tab owns its
//! own shell command, ANSI-parsed output, command history, and in-flight
//! execution state. The drawer-level input row operates on the active tab.

use crate::runner::runner_tab::{MAX_RUNNER_TABS, RunnerTab};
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
    /// Whether the command input has focus (can type into it).
    pub(crate) focused_input: bool,
    /// Discovered project tasks (Cargo.toml / package.json / Makefile /
    /// pyproject.toml), populated lazily when the Tasks dropdown opens.
    pub(crate) tasks: Vec<meow_engine::tasks::DiscoveredTask>,
    /// Whether the Tasks dropdown is open.
    pub(crate) tasks_open: bool,
    /// Selected index within the Tasks dropdown.
    pub(crate) tasks_selected: usize,
    /// All runner tabs (up to `MAX_RUNNER_TABS`).
    pub(crate) tabs: Vec<RunnerTab>,
    /// Index of the currently shown runner tab.
    pub(crate) active_tab: usize,
    /// Current bottom drawer height, clamped to [BOTTOM_DRAWER_MIN_H, BOTTOM_DRAWER_MAX_H].
    pub(crate) drawer_height: f32,
    /// Whether the drawer top-edge resizer sash is currently being dragged.
    pub(crate) dragging_drawer: bool,
    /// Screen y where the drawer drag began (for computing delta).
    pub(crate) drawer_drag_origin_y: f32,
    /// Drawer height when the drag began.
    pub(crate) drawer_drag_origin_h: f32,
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
            focused_input: false,
            tasks: Vec::new(),
            tasks_open: false,
            tasks_selected: 0,
            tabs: vec![RunnerTab::new(1, "Runner")],
            active_tab: 0,
            drawer_height: crate::tokens::BOTTOM_DRAWER_DEFAULT_H,
            dragging_drawer: false,
            drawer_drag_origin_y: 0.0,
            drawer_drag_origin_h: 0.0,
            todos: Vec::new(),
            todos_loading: false,
            todos_scanned: false,
            todos_rx: None,
        }
    }

    /// A reference to the active runner tab.
    pub(crate) fn active_tab(&self) -> Option<&RunnerTab> {
        self.tabs.get(self.active_tab)
    }

    /// A mutable reference to the active runner tab.
    pub(crate) fn active_tab_mut(&mut self) -> Option<&mut RunnerTab> {
        self.tabs.get_mut(self.active_tab)
    }

    /// The active tab's command input line.
    pub(crate) fn active_input(&self) -> String {
        self.active_tab()
            .map(|t| t.command.clone())
            .unwrap_or_default()
    }

    /// Set the active tab's command input line.
    pub(crate) fn set_active_input(&mut self, input: String) {
        if let Some(tab) = self.active_tab_mut() {
            tab.command = input;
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

    /// Whether any open buffer has LSP diagnostics.
    pub(crate) fn has_errors(view: &EditorView) -> bool {
        view.session.workspace.buffers.iter().any(|buf| {
            buf.path
                .as_ref()
                .is_some_and(|p| !view.session.lsp_state.diagnostics_for(p).is_empty())
        })
    }
}

impl RunnerState {
    /// Add a new runner tab, capped at `MAX_RUNNER_TABS`. Returns the new
    /// tab's index, or `None` if the cap is reached.
    pub(crate) fn add_tab(&mut self) -> Option<usize> {
        if self.tabs.len() >= MAX_RUNNER_TABS {
            return None;
        }
        let id = self.tabs.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let title = format!("Runner {}", id);
        self.tabs.push(RunnerTab::new(id, title));
        self.active_tab = self.tabs.len() - 1;
        Some(self.active_tab)
    }

    /// Close the tab at `index`, always keeping at least one tab.
    pub(crate) fn close_tab(&mut self, index: usize) {
        if self.tabs.len() <= 1 {
            return;
        }
        self.tabs.remove(index);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_state_has_one_tab() {
        let state = RunnerState::new();
        assert_eq!(state.tabs.len(), 1);
        assert_eq!(state.active_tab, 0);
    }

    #[test]
    fn add_tab_respects_cap() {
        let mut state = RunnerState::new();
        for _ in 0..MAX_RUNNER_TABS - 1 {
            assert!(state.add_tab().is_some());
        }
        assert_eq!(state.tabs.len(), MAX_RUNNER_TABS);
        assert!(state.add_tab().is_none());
        assert_eq!(state.tabs.len(), MAX_RUNNER_TABS);
    }

    #[test]
    fn close_tab_keeps_at_least_one() {
        let mut state = RunnerState::new();
        state.close_tab(0);
        assert_eq!(state.tabs.len(), 1);
    }

    #[test]
    fn close_active_tab_falls_back() {
        let mut state = RunnerState::new();
        state.add_tab();
        state.add_tab();
        state.active_tab = 1;
        state.close_tab(1);
        assert_eq!(state.tabs.len(), 2);
        assert_eq!(state.active_tab, 1);
        assert!(state.active_tab().is_some());
    }

    #[test]
    fn active_input_round_trips() {
        let mut state = RunnerState::new();
        state.set_active_input("cargo test --lib".to_string());
        assert_eq!(state.active_input(), "cargo test --lib");
    }
}
