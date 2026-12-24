//! Source Control sidebar state.
//!
//! Holds the git panel snapshot (branch + staged/unstaged files), the commit
//! message input, and async refresh state. Pure UI state — all git process
//! calls live in `meow_engine::git_panel`.

use std::sync::mpsc;

use gpui::ScrollHandle;
use gpui::prelude::*;

use crate::view::EditorView;
use meow_engine::git_panel::GitPanelSnapshot;

/// State for the Source Control sidebar (`Ctrl+Shift+G`).
pub(crate) struct GitSidebarState {
    /// Whether the sidebar is open.
    pub(crate) open: bool,
    /// Whether a background git refresh is in flight.
    pub(crate) loading: bool,
    /// Last fetched git snapshot.
    pub(crate) snapshot: GitPanelSnapshot,
    /// Commit message being typed.
    pub(crate) commit_input: String,
    /// Whether the commit input currently has focus.
    pub(crate) focused_commit: bool,
    /// Async error from stage/unstage/commit/fetch, shown in the sidebar.
    pub(crate) error: Option<String>,
    /// Scroll handle for the file list.
    pub(crate) scroll: ScrollHandle,
    /// Receive side of the async git snapshot channel, drained by a 25ms timer.
    snapshot_rx: Option<mpsc::Receiver<GitPanelSnapshot>>,
    /// Transmit side (cloned into the background thread).
    snapshot_tx: Option<mpsc::Sender<GitPanelSnapshot>>,
}

impl GitSidebarState {
    pub(crate) fn new() -> Self {
        Self {
            open: false,
            loading: false,
            snapshot: GitPanelSnapshot::default(),
            commit_input: String::new(),
            focused_commit: false,
            error: None,
            scroll: ScrollHandle::new(),
            snapshot_rx: None,
            snapshot_tx: None,
        }
    }
}

impl Default for GitSidebarState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorView {
    /// Start an async git snapshot fetch on a background thread. Results arrive
    /// on `snapshot_rx` and are drained by the 25ms UI timer.
    pub(crate) fn refresh_git_snapshot(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        let sidebar = &mut self.git_sidebar;
        sidebar.loading = true;
        sidebar.error = None;
        let (tx, rx) = mpsc::channel();
        sidebar.snapshot_tx = Some(tx.clone());
        sidebar.snapshot_rx = Some(rx);
        let root_owned = root.clone();
        std::thread::spawn(move || {
            let result = meow_engine::git_panel::fetch_git_snapshot(&root_owned);
            if let Ok(snapshot) = result {
                let _ = tx.send(snapshot);
            }
        });
        cx.notify();
    }

    /// Drain any pending async git snapshot result (called by the 25ms timer).
    pub(crate) fn drain_git_snapshot(&mut self, cx: &mut Context<Self>) {
        let sidebar = &mut self.git_sidebar;
        // Take the receiver out first so we can clear the slot without a
        // lingering borrow conflict.
        let rx = sidebar.snapshot_rx.take();
        let Some(rx) = rx else {
            return;
        };
        let mut got = false;
        while let Ok(snapshot) = rx.try_recv() {
            sidebar.snapshot = snapshot;
            sidebar.loading = false;
            got = true;
        }
        sidebar.snapshot_tx = None;
        if got {
            cx.notify();
        }
    }

    /// Stage a single file and refresh the snapshot.
    pub(crate) fn git_stage_file(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        match meow_engine::git_panel::git_stage_file(&root, rel_path) {
            Ok(()) => {
                self.git_sidebar.error = None;
                self.refresh_git_snapshot(cx);
            }
            Err(e) => {
                self.git_sidebar.error = Some(format!("stage failed: {e}"));
                self.git_sidebar.loading = false;
                cx.notify();
            }
        }
    }

    /// Unstage a single file and refresh the snapshot.
    pub(crate) fn git_unstage_file(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        match meow_engine::git_panel::git_unstage_file(&root, rel_path) {
            Ok(()) => {
                self.git_sidebar.error = None;
                self.refresh_git_snapshot(cx);
            }
            Err(e) => {
                self.git_sidebar.error = Some(format!("unstage failed: {e}"));
                self.git_sidebar.loading = false;
                cx.notify();
            }
        }
    }

    /// Commit staged changes with the current commit input message.
    pub(crate) fn git_commit_local(&mut self, cx: &mut Context<Self>) {
        let message = self.git_sidebar.commit_input.trim().to_string();
        if message.is_empty() {
            return;
        }
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        match meow_engine::git_panel::git_commit_local(&root, &message) {
            Ok(summary) => {
                self.git_sidebar.commit_input.clear();
                self.git_sidebar.error = None;
                self.git_sidebar.focused_commit = false;
                self.session
                    .workspace
                    .set_status(format!("Committed: {summary}"));
                self.refresh_git_snapshot(cx);
            }
            Err(e) => {
                self.git_sidebar.error = Some(format!("commit failed: {e}"));
                self.git_sidebar.loading = false;
                cx.notify();
            }
        }
    }

    /// Handle keyboard input in the commit box while the git sidebar is open.
    /// Returns `true` if the key was consumed.
    #[allow(dead_code)]
    pub(crate) fn handle_git_commit_input(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "Enter" => {
                if !keystroke.modifiers.shift {
                    // Shift+Enter = newline; Enter alone commits.
                    self.git_commit_local(cx);
                    return true;
                }
                false
            }
            "Escape" => {
                self.git_sidebar.commit_input.clear();
                cx.notify();
                true
            }
            "Backspace" => {
                self.git_sidebar.commit_input.pop();
                cx.notify();
                true
            }
            key if key.chars().count() == 1 => {
                self.git_sidebar.commit_input.push_str(key);
                cx.notify();
                true
            }
            _ => false,
        }
    }

    /// Handle git sidebar key input: only consumes when sidebar is open and
    /// commit input is focused. Returns `true` if the key was consumed.
    #[allow(dead_code)]
    pub(crate) fn handle_git_keys(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.git_sidebar.open || !self.git_sidebar.focused_commit {
            return false;
        }
        self.handle_git_commit_input(keystroke, cx)
    }
}
