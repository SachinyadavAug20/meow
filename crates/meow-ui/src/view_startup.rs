//! Post-construction startup initialization for [`EditorView`](crate::view::EditorView).
//!
//! Extracts the session/state recording, config reload, QA action, git status,
//! keymap loading, LSP init, and session restore from `EditorView::new` so that
//! `view.rs` stays under the 300 LOC cap.

use crate::view::EditorView;
use gpui::{Context, Window};

impl EditorView {
    /// Run all post-construction startup steps: record the workspace root and
    /// recent workspace, apply config, handle QA actions, refresh git status,
    /// load keymaps, focus the window, init LSP, and restore the session.
    pub(crate) fn init_startup(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        should_restore_session: bool,
    ) {
        // Record the workspace root in the XDG session state store.
        if let Some(root) = self.session.workspace.root_dir.as_deref() {
            self.state_store.record_workspace(root);
        }
        // Record this workspace in the recent-workspaces store
        // (~/.config/meow/recent.json) so Ctrl+Shift+R can switch to it later.
        // Skipped under MEOW_QA_ACTION to keep Visual QA deterministic.
        if std::env::var("MEOW_QA_ACTION").is_err()
            && let Some(root) = self.session.workspace.root_dir.as_deref()
        {
            let _ = meow_engine::recent_workspaces::record_recent(root);
        }
        // Reveal the active file in the explorer tree on startup (CLI arg or
        // QA action opened a file) so the sidebar shows the right file selected.
        if let Some(buf) = self.session.workspace.active_buffer()
            && let Some(path) = buf.path.as_deref()
            && let Some(explorer) = self.session.explorer.as_mut()
        {
            explorer.reveal_path(path);
            // Record the opened file in the MRU list.
            self.state_store.record_file_open(path);
        }
        // Load saved config (theme, fonts, editor options) from
        // ~/.config/meow/config.toml + <workspace>/.meow/config.toml so it
        // applies automatically on launch. This runs before the QA action so
        // that MEOW_QA_ACTION=light_theme can still override deterministically.
        self.reload_config(cx);
        // Deterministic visual-QA trigger: only active when MEOW_QA_ACTION is
        // set (zero overhead in normal usage). Lets the QA harness reach every
        // UI state without flaky OS keyboard injection.
        self.apply_qa_action(cx);
        // Kick off an async git-status refresh so Explorer/tab badges are
        // populated without blocking the UI thread.
        self.refresh_git_status(cx);
        // Load custom keymaps from .meow/keymaps.toml files.
        self.load_keymaps(cx);
        // Immediate focus so Home Screen keys work on Wayland/Hyprland without
        // an initial click, plus the activation observer below handles
        // re-focus whenever the window is (re)activated by the compositor.
        window.focus(&self.focus_handle);
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                window.focus(&this.focus_handle);
                this.focused = true;
                // External disk-change detection on window focus regain.
                if this.session.check_active_buffer_external_changes() {
                    cx.notify();
                }
            }
        })
        .detach();
        // Trigger an immediate first paint so GPUI never submits a blank/black
        // first frame on Wayland/Hyprland cold start.
        cx.notify();
        // Initialize the LSP manager + zero-polling wake task.
        self.lsp_init(cx);
        // Open the active buffer's document (lazily spawns its language server).
        self.lsp_open_active_document();
        // Restore the saved workspace session (tabs, cursor, scroll, sidebar,
        // split) when launching with no file argument and QA mode is off.
        if should_restore_session {
            self.restore_workspace_session_if_empty(cx);
        }
        // Cache the project-rules source so the composer badge can render
        // without disk I/O on every frame, then start the watcher.
        if let Some(root) = self.session.workspace.root_dir.clone() {
            self.luna_ui.rules_source =
                meow_engine::luna::load_project_rules(&root).map(|r| r.source_rel);
            self.start_workspace_watcher(&root);
        }
    }
}
