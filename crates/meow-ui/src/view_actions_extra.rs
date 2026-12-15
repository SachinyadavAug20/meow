//! Additional EditorView methods — kept separate so `view_actions.rs` stays
//! under the 300 LOC cap.

use crate::view::EditorView;
use gpui::{Context, Window};
use meow_core::Mode;

impl EditorView {
    /// Jump to line `n` (1-based) in the active buffer, leaving the Home
    /// Screen if open. Used by Quick Open's `:N` prefix.
    pub(crate) fn goto_line(&mut self, line: usize, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.session.vim.mode = Mode::Normal;
        let line_idx = line.saturating_sub(1);
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            let last = buf.line_count().saturating_sub(1);
            let target = line_idx.min(last);
            buf.set_cursor_position(meow_core::Position {
                line: target,
                col: 0,
            });
        }
        self.sync_scroll(line_idx);
        cx.notify();
    }

    /// Navigate to the next (or previous) search match, recentering the
    /// canvas on the match. Used by the floating find widget's ↑/↓ buttons.
    pub(crate) fn find_next(&mut self, window: &mut Window, forward: bool, cx: &mut Context<Self>) {
        let Some((pattern, _)) = &self.session.vim.last_search else {
            return;
        };
        if pattern.is_empty() {
            return;
        }
        let key = if forward {
            meow_core::KeyInput::Char('n')
        } else {
            meow_core::KeyInput::Char('N')
        };
        let outcome = self.session.handle_key(key);
        if outcome.quit {
            cx.quit();
        }
        // Sync scroll to the (possibly moved) cursor.
        if let Some(buf) = self.session.workspace.active_buffer() {
            let pos = buf.cursor_position();
            self.sync_scroll(pos.line);
            let canvas_w = window.bounds().size.width.to_f64() as f32 - self.canvas_origin_x;
            self.sync_horizontal_scroll(pos.line, pos.col, canvas_w);
        }
        cx.notify();
    }

    /// Toggle case sensitivity for the active search.
    pub(crate) fn toggle_search_case(&mut self, cx: &mut Context<Self>) {
        self.session.vim.search_force_ic = Some(!self.session.vim.search_force_ic.unwrap_or(false));
        cx.notify();
    }

    /// Close the active search overlay, returning to Normal mode.
    pub(crate) fn close_search(&mut self, cx: &mut Context<Self>) {
        self.session.vim.search_buf.clear();
        self.session.vim.mode = Mode::Normal;
        cx.notify();
    }

    /// Reopen the most recently closed file tab at its last cursor position
    /// (`Ctrl+Shift+T`).
    pub(crate) fn reopen_closed_tab(&mut self, cx: &mut Context<Self>) {
        let reopened = self.session.workspace.reopen_closed_tab();
        if reopened && let Some(buf) = self.session.workspace.active_buffer() {
            self.sync_scroll(buf.cursor_position().line);
        }
        cx.notify();
    }

    /// Open the Explorer sidebar, expand all ancestors of `path`, and select
    /// that folder. Used by clickable breadcrumb segments.
    pub(crate) fn reveal_breadcrumb_segment(
        &mut self,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        self.session.workspace.home_screen = false;
        if !self.session.workspace.sidebar_open {
            self.session.workspace.sidebar_open = true;
        }
        if self.session.explorer.is_none()
            && let Some(root) = self.session.workspace.root_dir.as_deref()
        {
            self.session.explorer = Some(meow_engine::explorer::FileExplorer::new(root));
        }
        if let Some(e) = &mut self.session.explorer {
            e.reveal_path(path);
        }
        self.session.vim.mode = meow_core::Mode::FileExplorer;
        cx.notify();
    }

    /// Show a transient toast notification that auto-dismisses after ~2.5s.
    pub(crate) fn show_toast(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        let id = self.toast_manager.show(message.into(), 2500);
        // Auto-dismiss after 2.5s using a GPUI background timer with a
        // WeakEntity guard so it can never panic if the view is dropped.
        let entity = cx.entity();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(2500))
                .await;
            if let Some(view) = this.upgrade() {
                view.update(cx, |view, cx| {
                    view.toast_manager.dismiss(id);
                    cx.notify();
                })
                .ok();
            }
            let _ = entity;
        })
        .detach();
        cx.notify();
    }
}
