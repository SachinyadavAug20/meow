//! View action helpers: search, preview state, sidebar, tasks, keymaps, and
//! editing operations (line comments, select all, copy/cut).
use gpui::{Context, Window};
use meow_core::{Language, Mode};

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
            let selected = e.selected;
            self.scroll_explorer_to(selected, gpui::ScrollStrategy::Center);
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
            Language::Rust
            | Language::TypeScript
            | Language::JavaScript
            | Language::Go
            | Language::C
            | Language::Cpp
            | Language::CSharp
            | Language::Java
            | Language::Kotlin
            | Language::Swift
            | Language::Zig
            | Language::Dart
            | Language::Scala => "//",
            Language::Python | Language::Toml | Language::Json => "#",
            Language::Markdown | Language::PlainText | Language::Shell => "#",
            Language::Sql | Language::Yaml => "#",
            Language::Html | Language::Xml | Language::Vue | Language::Svelte => "<!-- -->",
            Language::Css | Language::Scss => "/* */",
            Language::Lua
            | Language::Elixir
            | Language::Haskell
            | Language::R
            | Language::Julia
            | Language::Nix
            | Language::Env
            | Language::Wasm => "#",
            Language::Dockerfile
            | Language::Makefile
            | Language::Terraform
            | Language::Graphql
            | Language::Php => "#",
            _ => "//",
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

    /// Refresh the async git-status cache for the current workspace root.
    pub(crate) fn refresh_git_status(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let status = cx
                .background_executor()
                .spawn(async move { meow_engine::git_status::GitStatus::refresh(&root) })
                .await;
            if let Some(view) = this.upgrade() {
                view.update(cx, |view, cx| {
                    view.git_status = status;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
}
