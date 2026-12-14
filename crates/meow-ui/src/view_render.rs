use gpui::{
    Background, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    Styled, Window, div,
};
use meow_core::Mode;
use meow_engine::syntax::Highlighter;
use meow_engine::workspace_search::{find_from, smart_case};

use crate::{
    breadcrumb, canvas, canvas_painting, overlays, overlays_grep, sidebar, status_bar, tab_bar,
};
use crate::{home_screen, view::EditorView};

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }

        // Home Screen: shown when no file buffer is active.
        if self.session.workspace.home_screen {
            return div()
                .track_focus(&self.focus_handle)
                .on_key_down(cx.listener(Self::handle_key_down))
                .size_full()
                .bg(Background::from(gpui::rgb(self.theme.background)))
                .child(home_screen::render_home_screen(
                    &self.session.workspace,
                    &self.theme,
                    cx,
                    &mut self.home_cat,
                ));
        }

        let b = window.bounds();
        (self.cell_w, self.cell_h) = canvas_painting::measure_cell_metrics(
            window,
            b.size.width.to_f64() as f32,
            b.size.height.to_f64() as f32,
        );
        self.screen_rows = ((b.size.height.to_f64()
            - tab_bar::TAB_BAR_HEIGHT as f64
            - status_bar::STATUS_BAR_HEIGHT as f64)
            / self.cell_h as f64)
            .max(5.0) as usize;
        self.canvas_origin_x = if self.session.workspace.sidebar_open {
            sidebar::SIDEBAR_WIDTH
        } else {
            0.0
        };
        // Copy all buffer data needed for this frame before borrowing the
        // syntax cache mutably. This ends the immutable borrow of self.
        let (
            buf_title,
            language_str,
            cursor_pos,
            dirty,
            buffer_id,
            revision,
            language,
            line_count,
            line_texts,
        ) = {
            let b = self.get_buffer().expect("home screen handled above");
            (
                b.title().to_string(),
                match b.language {
                    meow_core::Language::Rust => "Rust",
                    meow_core::Language::Toml => "TOML",
                    meow_core::Language::TypeScript => "TypeScript",
                    meow_core::Language::JavaScript => "JavaScript",
                    meow_core::Language::Python => "Python",
                    meow_core::Language::Go => "Go",
                    meow_core::Language::Json => "JSON",
                    meow_core::Language::Markdown => "Markdown",
                    meow_core::Language::PlainText => "Text",
                }
                .to_string(),
                b.cursor_position(),
                b.dirty,
                b.id,
                b.revision,
                b.language,
                b.line_count(),
                (0..b.line_count())
                    .map(|i| b.line_str(i).unwrap_or_default())
                    .collect::<Vec<_>>(),
            )
        };
        let mode_label = self.session.vim.mode_label().to_string();
        let mode_color = self.theme.mode_color(self.session.vim.mode);
        let theme = self.theme.clone();
        let cursor_visible = matches!(
            self.session.vim.mode,
            Mode::Normal | Mode::Insert | Mode::Visual | Mode::VisualLine | Mode::Replace
        );
        let status_msg = self
            .session
            .workspace
            .status_message
            .as_deref()
            .unwrap_or("");
        let highlighter = Highlighter::default();
        let all_lines = self.syntax_cache.get_or_rebuild(
            buffer_id,
            revision,
            language,
            &line_texts,
            &highlighter,
        );
        let visible_lines: Vec<(usize, String, Vec<meow_core::HighlightSpan>)> = (0..self
            .screen_rows)
            .map(|i| self.session.workspace.scroll_top + i)
            .take_while(|&row| row < line_count)
            .map(|row| {
                let (text, spans) = &all_lines[row];
                (row, text.clone(), spans.clone())
            })
            .collect();
        let tabs = tab_bar::render_tab_bar(
            &self.session.workspace.buffers,
            self.session.workspace.active_buffer,
            &theme,
            cx,
        );
        let dirty_mark = if dirty { " [+]" } else { "" };
        let status_text = format!(
            "{dirty_mark} {} | Ln {}, Col {} | {}",
            buf_title,
            cursor_pos.line + 1,
            cursor_pos.col + 1,
            language_str
        );
        // Search match count `[current/total]` (1-based; `[0/0]` when no matches).
        // Use the live `search_buf` while in Search mode, `last_search` otherwise.
        let search_pattern = match self.session.vim.mode {
            meow_core::Mode::Search { .. } => {
                if self.session.vim.search_buf.is_empty() {
                    None
                } else {
                    Some(self.session.vim.search_buf.as_str())
                }
            }
            _ => self
                .session
                .vim
                .last_search
                .as_ref()
                .map(|(p, _)| p.as_str()),
        };
        let search_info = search_pattern.map(|pattern| {
            let case_sensitive = smart_case(pattern);
            let pat_len = pattern.chars().count();
            let cursor = cursor_pos;
            let mut total = 0usize;
            let mut current_idx = 0usize;
            for (line, line_str) in line_texts.iter().enumerate().take(line_count) {
                let mut start = 0;
                while let Some(col) = find_from(line_str, pattern, start, case_sensitive) {
                    total += 1;
                    let end = col + pat_len;
                    if current_idx == 0
                        && line == cursor.line
                        && cursor.col >= col
                        && cursor.col < end
                    {
                        current_idx = total;
                    }
                    start = end;
                }
            }
            // If there are matches but the cursor isn't on one (shouldn't happen
            // with live preview), default to the first match.
            if total > 0 && current_idx == 0 {
                current_idx = 1;
            }
            format!(" [{current_idx}/{total}]")
        });
        let status_text = format!("{status_text}{}", search_info.unwrap_or_default());
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(Background::from(gpui::rgb(theme.background)))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .child(tabs)
            .child(breadcrumb::render_breadcrumb(
                &self.session.workspace,
                &theme,
            ))
            .child({
                let mut editor_area = div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(if self.session.workspace.sidebar_open {
                        let mode = self.session.vim.mode;
                        sidebar::render_sidebar(
                            &self.session.workspace,
                            self.session.explorer.as_ref(),
                            mode,
                            &theme,
                            cx,
                        )
                    } else {
                        div()
                    })
                    .child(canvas::render_canvas(canvas::CanvasProps {
                        visible_lines: visible_lines.clone(),
                        cursor_pos,
                        selection: self.session.selection,
                        scroll_top: self.session.workspace.scroll_top,
                        vim_mode: self.session.vim.mode,
                        cursor_visible,
                        line_count,
                        scroll_left: self.session.workspace.scroll_left,
                        show_relative: self.session.workspace.show_relative_numbers,
                        theme: theme.clone(),
                        search_pattern: match self.session.vim.mode {
                            meow_core::Mode::Search { .. } => {
                                if self.session.vim.search_buf.is_empty() {
                                    None
                                } else {
                                    Some(self.session.vim.search_buf.clone())
                                }
                            }
                            _ => self
                                .session
                                .vim
                                .last_search
                                .as_ref()
                                .map(|(p, _)| p.clone()),
                        },
                        font: gpui::font("FiraCode Nerd Font"),
                    }));
                editor_area
                    .interactivity()
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::handle_mouse_down));
                editor_area
            })
            .child(if matches!(self.session.vim.mode, Mode::Command) {
                overlays::render_command_bar(&self.session.vim, &theme)
            } else {
                div()
            })
            .child(if matches!(self.session.vim.mode, Mode::Search { .. }) {
                overlays::render_search_bar(&self.session.vim, &theme)
            } else {
                div()
            })
            .child(status_bar::render_status_bar(
                &mode_label,
                mode_color,
                &status_text,
                status_msg,
                &theme,
            ))
            .child(if matches!(self.session.vim.mode, Mode::FilePicker) {
                overlays::render_file_picker(
                    window,
                    &self.session.vim,
                    &self.session.workspace,
                    &theme,
                )
            } else {
                div()
            })
            .child(if matches!(self.session.vim.mode, Mode::LiveGrep) {
                overlays_grep::render_grep(
                    window,
                    self.session.grep.as_ref().expect("grep open"),
                    &self.session.workspace,
                    &theme,
                    cx,
                )
            } else {
                div()
            })
    }
}
