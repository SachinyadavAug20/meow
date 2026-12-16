//! View action helpers: search, preview state, sidebar, tasks, keymaps, and
//! editing operations (line comments, select all, copy/cut).
use gpui::{Context, Window};
use meow_core::{Language, Mode, PreviewMode, buffer_kind::BufferKind};

use crate::preview::PreviewState;
use crate::view::EditorView;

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

    /// Sync `preview_state` to the active buffer's `BufferKind`/`PreviewMode`.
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
    pub(crate) fn sidebar_transition(sidebar_open: bool, vim_mode: Mode) -> (bool, Mode) {
        let already_focused = vim_mode == Mode::FileExplorer;
        match (sidebar_open, already_focused) {
            (false, _) => (true, Mode::FileExplorer),
            (true, false) => (true, Mode::FileExplorer),
            (true, true) => (false, Mode::Normal),
        }
    }

    /// Toggle line comments on the current line (or all selected lines).
    ///
    /// Language-aware: `//` for C-family, `#` for Python/Ruby/shell, `--` for
    /// SQL, `<!-- -->` for HTML/XML. If the first selected line is already
    /// commented, uncomments all selected lines; otherwise comments them.
    pub(crate) fn toggle_line_comment(&mut self, cx: &mut Context<Self>) {
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return;
        };
        let comment = match buf.language {
            Language::Rust | Language::TypeScript | Language::JavaScript | Language::Go => "//",
            Language::Python | Language::Toml | Language::Json => "#",
            Language::Markdown | Language::PlainText => "#",
        };

        let anchor = self.session.selection.anchor.line;
        let head = self.session.selection.head.line;
        let (start, end) = if anchor <= head {
            (anchor, head)
        } else {
            (head, anchor)
        };

        let mut all_commented = true;
        for line in start..=end {
            let line_str = buf.line_str(line).unwrap_or_default();
            let trimmed = line_str.trim_start();
            if !trimmed.starts_with(comment) {
                all_commented = false;
                break;
            }
        }

        for line in start..=end {
            let line_str = buf.line_str(line).unwrap_or_default();
            let trimmed = line_str.trim_start();
            let indent = line_str.len() - trimmed.len();
            let new_line = if all_commented {
                let rest = trimmed.strip_prefix(comment).unwrap_or(trimmed);
                let rest = rest.strip_prefix(' ').unwrap_or(rest);
                format!("{}{}", " ".repeat(indent), rest)
            } else {
                format!("{} {} {}", " ".repeat(indent), comment, trimmed)
            };
            if new_line != line_str {
                let start_char = buf.pos_to_char(meow_core::Position { line, col: 0 });
                let line_len = buf.line_len(line).unwrap_or(0);
                let end_char = buf.pos_to_char_inclusive(meow_core::Position {
                    line,
                    col: line_len,
                });
                buf.replace_range(start_char, end_char, &new_line);
            }
        }
        cx.notify();
    }

    /// Select all text in the active buffer (Ctrl+A in Normal mode).
    pub(crate) fn select_all(&mut self, cx: &mut Context<Self>) {
        let Some(buf) = self.session.workspace.active_buffer() else {
            return;
        };
        let last_line = buf.line_count().saturating_sub(1);
        let last_col = buf.line_len(last_line).unwrap_or(0);
        self.session.selection = meow_core::Selection::new(
            meow_core::Position { line: 0, col: 0 },
            meow_core::Position {
                line: last_line,
                col: last_col,
            },
        );
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(meow_core::Position {
                line: last_line,
                col: last_col,
            });
        }
        self.session.vim.mode = Mode::Visual;
        cx.notify();
    }
}
