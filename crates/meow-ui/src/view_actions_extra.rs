//! Additional EditorView methods — kept separate so `view_actions.rs` stays
//! under the 300 LOC cap.

use crate::preview;
use crate::preview::PreviewState;
use crate::view::EditorView;
use gpui::{Context, Div, Window};
use meow_core::{Mode, PreviewMode, buffer_kind::BufferKind};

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

    /// (Re)install preview state for the active buffer based on its `BufferKind`.
    pub(crate) fn ensure_preview_state(&mut self, kind: BufferKind, cx: &mut Context<Self>) {
        self.preview_state = Some(PreviewState::new(kind));
        cx.notify();
    }

    /// Sync `preview_state` to the active buffer's `BufferKind`/`PreviewMode`:
    /// install it for non-text buffers; for text buffers mirror the buffer's
    /// own `preview_mode`.
    pub(crate) fn sync_preview_state(&mut self, cx: &mut Context<Self>) {
        let buf = self.session.workspace.active_buffer();
        let kind = buf.map(|b| b.kind).unwrap_or(BufferKind::Text);
        let mode = buf.map(|b| b.preview_mode).unwrap_or(PreviewMode::Code);
        match kind {
            BufferKind::Text => {
                self.preview_state = Some(PreviewState {
                    kind,
                    mode,
                    zoom: 1.0,
                    fit: true,
                    bg: Default::default(),
                });
                cx.notify();
            }
            _ => self.ensure_preview_state(kind, cx),
        }
    }

    pub(crate) fn set_preview_mode(&mut self, mode: PreviewMode, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.mode = mode;
        }
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.preview_mode = mode;
        }
        cx.notify();
    }

    pub(crate) fn cycle_preview_mode(&mut self, cx: &mut Context<Self>) {
        let new_mode = self
            .preview_state
            .as_mut()
            .map(|s| {
                s.cycle_mode();
                s.mode
            })
            .unwrap_or(PreviewMode::Code);
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.preview_mode = new_mode;
        }
        cx.notify();
    }

    pub(crate) fn zoom_preview_in(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.zoom_in();
        }
        cx.notify();
    }

    pub(crate) fn zoom_preview_out(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.zoom_out();
        }
        cx.notify();
    }

    pub(crate) fn toggle_preview_fit(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.fit = !s.fit;
        }
        cx.notify();
    }

    pub(crate) fn cycle_preview_bg(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.cycle_bg();
        }
        cx.notify();
    }

    pub(crate) fn pdf_prev_page(&mut self, _cx: &mut Context<Self>) {}

    pub(crate) fn pdf_next_page(&mut self, _cx: &mut Context<Self>) {}

    /// Pure 3-state sidebar transition. Returns `(new_sidebar_open, new_mode)`.
    ///
    ///  - Closed → open + FileExplorer
    ///  - Open + not focused → stay open + FileExplorer
    ///  - Open + focused → closed + Normal
    pub(crate) fn sidebar_transition(sidebar_open: bool, vim_mode: Mode) -> (bool, Mode) {
        let already_focused = vim_mode == Mode::FileExplorer;
        match (sidebar_open, already_focused) {
            (false, _) => (true, Mode::FileExplorer),
            (true, false) => (true, Mode::FileExplorer),
            (true, true) => (false, Mode::Normal),
        }
    }

    /// Render a non-text buffer (image / PDF / binary) as a dedicated preview.
    pub(crate) fn render_preview_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &crate::theme::Theme,
        s: &crate::view::BufferSnapshot,
    ) -> Div {
        let path = self
            .session
            .workspace
            .active_buffer()
            .and_then(|b| b.path.as_deref())
            .unwrap_or(std::path::Path::new(""))
            .to_path_buf();
        let state = self
            .preview_state
            .as_ref()
            .cloned()
            .expect("preview state for non-text buffer");
        match s.kind {
            meow_core::buffer_kind::BufferKind::Image => {
                preview::image::render_image_view(self, window, cx, theme, &path, &state)
            }
            meow_core::buffer_kind::BufferKind::Pdf => {
                preview::pdf::render_pdf_view(self, window, cx, theme, &path, &state)
            }
            meow_core::buffer_kind::BufferKind::Binary => {
                preview::binary::render_binary_view(self, cx, theme, &path, &state)
            }
            meow_core::buffer_kind::BufferKind::Text => unreachable!(),
        }
    }

    /// Render a text buffer (Markdown / SVG) in rich preview mode.
    pub(crate) fn render_text_preview(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &crate::theme::Theme,
        _s: &crate::view::BufferSnapshot,
    ) -> Div {
        let path = self
            .session
            .workspace
            .active_buffer()
            .and_then(|b| b.path.as_deref())
            .unwrap_or(std::path::Path::new(""))
            .to_path_buf();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext == "svg" {
            let state = self.preview_state.as_ref().cloned().expect("preview state");
            return preview::image::render_image_view(self, window, cx, theme, &path, &state);
        }
        let base_dir = path.parent();
        let buf = self
            .session
            .workspace
            .active_buffer()
            .expect("active buffer");
        let src = buf.rope.to_string();
        let doc = meow_core::parse_markdown(&src);
        preview::markdown::render_markdown_preview(
            self,
            window,
            cx,
            theme,
            Some(path.as_path()),
            &doc,
            base_dir,
        )
    }
}
