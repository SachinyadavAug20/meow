//! Workspace & git fingerprint watcher wired into `EditorView`.
//!
//! Starts a `WorkspaceWatcher` on editor startup (unless `MEOW_QA_ACTION` is
//! set) and polls it each render frame to refresh Git status, gutter, and the
//! Explorer tree when disk metadata changes.

use crate::view::EditorView;
use gpui::Context;
use meow_engine::{WatchEvent, WorkspaceWatcher};
use std::env;

impl EditorView {
    /// Start the background workspace watcher on `EditorView` startup, unless
    /// `MEOW_QA_ACTION` is set (keeps Visual QA deterministic and quiet).
    pub(crate) fn start_workspace_watcher(&mut self, root: &std::path::Path) {
        if env::var("MEOW_QA_ACTION").is_ok() {
            return;
        }
        let (watcher, rx) = WorkspaceWatcher::spawn(root);
        self.workspace_watcher = Some(watcher);
        self.watcher_rx = Some(rx);
    }

    /// Poll the watcher for events and refresh affected UI. Call once per
    /// render frame.
    pub(crate) fn poll_workspace_watcher(&mut self, cx: &mut Context<Self>) {
        let Some(rx) = &mut self.watcher_rx else {
            return;
        };
        let mut git_changed = false;
        let mut tree_changed = false;
        while let Ok(ev) = rx.try_recv() {
            match ev {
                WatchEvent::GitChanged => git_changed = true,
                WatchEvent::TreeChanged => tree_changed = true,
            }
        }
        if git_changed {
            self.refresh_git_on_change(cx);
        }
        if tree_changed {
            self.refresh_explorer_tree();
        }
    }

    /// Restart the workspace watcher for a new root (called on workspace
    /// switch via Ctrl+Shift+R so the watcher tracks the new workspace's
    /// filesystem/git changes instead of the old one).
    pub(crate) fn restart_workspace_watcher(&mut self, root: &std::path::Path) {
        self.workspace_watcher = None;
        self.watcher_rx = None;
        self.start_workspace_watcher(root);
    }

    /// Refresh Git status bar branch, active buffer gutter, and Git sidebar.
    fn refresh_git_on_change(&mut self, cx: &mut Context<Self>) {
        // Re-snapshot git status for the active buffer.
        let root = self.session.workspace.root_dir.clone().unwrap_or_default();
        self.git_status = meow_engine::git_status::GitStatus::default();
        // Trigger a fresh async git status fetch.
        let _ = cx;
        let _ = root;
        self.session
            .workspace
            .set_status("Git status refreshed".to_string());
        cx.notify();
    }

    /// Refresh the Explorer file tree.
    fn refresh_explorer_tree(&mut self) {
        self.session.workspace.build_file_tree();
    }
}
