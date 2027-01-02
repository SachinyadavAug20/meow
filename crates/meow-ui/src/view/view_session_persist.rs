//! Workspace session save/restore wiring for [`EditorView`](crate::view::EditorView).
//!
//! `persist_workspace_session()` snapshots open tabs, active tab, cursor,
//! scroll, sidebar, and split state to the XDG state dir.
//! `restore_workspace_session_if_empty()` reopens them on startup when no file
//! argument was passed and `MEOW_QA_ACTION` is unset (kept 100% deterministic
//! for Visual QA).
//!
//! Pure Rust + `meow-engine`; the only gpui type touched is `Context` for
//! `cx.notify()`.

use gpui::Context;
use meow_core::Position;
use meow_engine::workspace_session::SESSION_VERSION;
use meow_engine::workspace_session::{
    SavedTab, WorkspaceSessionFile, load_workspace_session, save_workspace_session,
};

impl crate::view::EditorView {
    /// Snapshot the current workspace state (open tabs, active tab index,
    /// per-buffer cursor + scroll, sidebar, split) to the XDG state dir.
    /// No-op when `MEOW_QA_ACTION` is set so Visual QA runs are 100%
    /// deterministic.
    pub(crate) fn persist_workspace_session(&mut self) {
        if std::env::var("MEOW_QA_ACTION").is_ok() {
            return;
        }
        let Some(root) = self.session.workspace.root_dir.as_deref() else {
            return;
        };
        let mut tabs = Vec::new();
        for buf in self.session.workspace.buffers.iter() {
            // Only persist file-backed buffers whose path lives inside the
            // workspace root (skip scratch, Tutor, Help, etc.).
            let Some(path) = buf.path.as_deref() else {
                continue;
            };
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let rel_path = rel.to_string_lossy().to_string();
            let pos = buf.cursor_position();
            let scroll_row = self
                .session
                .workspace
                .buffer_scroll
                .get(&buf.id)
                .map(|s| s.top_line)
                .unwrap_or(self.session.workspace.scroll_top);
            tabs.push(SavedTab {
                rel_path,
                pinned: false,
                cursor_line: pos.line,
                cursor_col: pos.col,
                scroll_row,
            });
        }
        if tabs.is_empty() {
            // Nothing to restore; don't clobber an existing session file.
            return;
        }
        // Secondary pane active file (relative to root), if any.
        let secondary_active_file = self
            .split
            .secondary_buffer_idx
            .and_then(|idx| self.session.workspace.buffers.get(idx))
            .and_then(|b| b.path.as_deref())
            .and_then(|path| path.strip_prefix(root).ok())
            .map(|p| p.to_string_lossy().to_string());
        let state = WorkspaceSessionFile {
            version: SESSION_VERSION,
            active_tab: self.session.workspace.active_buffer,
            split_ratio: self.split.split_ratio,
            secondary_active_file,
            sidebar_open: self.session.workspace.sidebar_open,
            sidebar_width: self.workbench.sidebar_width,
            drawer_open: false,
            drawer_height: 0.0,
            tabs,
        };
        let _ = save_workspace_session(root, &state);
    }

    /// Restore the saved workspace session on startup.
    ///
    /// Caller must ensure this is only invoked when no explicit file argument
    /// was passed and `MEOW_QA_ACTION` is unset. Reopens each still-existing
    /// file, restores its `(cursor_line, cursor_col)` clamped to buffer bounds,
    /// switches to `active_tab`, and restores `sidebar_open` / split state.
    pub(crate) fn restore_workspace_session_if_empty(&mut self, cx: &mut Context<Self>) {
        if std::env::var("MEOW_QA_ACTION").is_ok() {
            return;
        }
        let Some(root) = self.session.workspace.root_dir.as_deref() else {
            return;
        };
        let root = root.to_path_buf();
        let Some(session) = load_workspace_session(&root) else {
            return;
        };
        if session.tabs.is_empty() {
            return;
        }
        // Clone tabs while we hold only an immutable borrow; we need a mutable
        // borrow of the workspace to reopen files below.
        let tabs = session.tabs.clone();
        let active_tab = session.active_tab;
        let sidebar_open = session.sidebar_open;
        let sidebar_width = session.sidebar_width;
        let split_ratio = session.split_ratio;

        // Reopen each still-existing file in order, tracking buffer indices so
        // we can switch to `active_tab` at the end. The first open replaces the
        // scratch buffer (if present); subsequent opens push new tabs.
        let mut opened_indices: Vec<usize> = Vec::new();
        for tab in &tabs {
            let abs = root.join(&tab.rel_path);
            if !abs.is_file() {
                continue;
            }
            let idx = self.session.workspace.open_file_replacing_scratch(&abs);
            opened_indices.push(idx);
            if let Some(buf) = self.session.workspace.buffers.get_mut(idx) {
                // Clamp cursor to buffer bounds.
                let line_count = buf.line_count();
                let target_line = tab.cursor_line.min(line_count.saturating_sub(1));
                let line_len = buf.line_len(target_line).unwrap_or(0).saturating_sub(1);
                let target_col = tab.cursor_col.min(line_len);
                buf.set_cursor_position(Position {
                    line: target_line,
                    col: target_col,
                });
                // Remember per-buffer scroll.
                self.session.workspace.buffer_scroll.insert(
                    buf.id,
                    meow_engine::workspace_scroll::BufferScrollState {
                        top_line: tab.scroll_row,
                        left_col: 0,
                    },
                );
            }
        }
        if opened_indices.is_empty() {
            return;
        }
        // Switch to the saved active tab, clamped into range.
        let active = active_tab.min(opened_indices.len().saturating_sub(1));
        self.session.workspace.switch_buffer(active);
        // Apply the active buffer's saved scroll.
        if let Some(buf) = self.session.workspace.active_buffer()
            && let Some(state) = self.session.workspace.buffer_scroll.get(&buf.id)
        {
            self.session.workspace.scroll_top = state.top_line;
            self.session.workspace.scroll_left = state.left_col;
        }
        // Restore sidebar / split state, clamped to sane ranges.
        self.session.workspace.sidebar_open = sidebar_open;
        self.workbench.sidebar_width = sidebar_width.clamp(180.0, 480.0);
        if split_ratio > 0.0 {
            let current_idx = self.session.workspace.active_buffer;
            let buffer_count = self.session.workspace.buffers.len();
            self.split.toggle(current_idx, buffer_count);
            self.split.set_split_ratio(split_ratio);
        }
        cx.notify();
    }
}
