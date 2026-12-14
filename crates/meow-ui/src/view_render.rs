use gpui::{
    Background, Context, InteractiveElement, IntoElement, ParentElement, Render, ShapedLine,
    Styled, Window, div, px,
};
use meow_core::{Mode, TokenKind, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;

use crate::{
    activity_rail, canvas_painting, canvas_text, overlays, overlays_grep, tab_bar,
    view::EditorView, view_layout,
};

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }

        let b = self.get_buffer(); // Option<&Buffer> — no unwrap, works when None

        // Buffer-dependent data (only when a buffer is active).
        let buffer_data = b.map(|buf| {
            (
                buf.title().to_string(),
                match buf.language {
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
                buf.cursor_position(),
                buf.dirty,
                buf.id,
                buf.revision,
                buf.language,
                buf.line_count(),
                (0..buf.line_count())
                    .map(|i| buf.line_str(i).unwrap_or_default())
                    .collect::<Vec<_>>(),
            )
        });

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

        // Main panel: editor UI when a buffer is active, Home Screen otherwise.
        let main_panel = match buffer_data {
            Some((
                buf_title,
                language_str,
                cursor_pos,
                dirty,
                buffer_id,
                revision,
                language,
                line_count,
                line_texts,
            )) => {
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
                self.shaped_line_cache
                    .set_revision(revision, self.session.workspace.scroll_left);
                let font = gpui::font("FiraCode Nerd Font");
                let font_size = gpui::px(canvas_painting::FONT_SIZE);
                let mut shaped_lines: Vec<ShapedLine> = Vec::with_capacity(visible_lines.len());
                for (row, line_text, spans) in &visible_lines {
                    let mut runs: Vec<gpui::TextRun> = Vec::new();
                    let mut last_end = 0;
                    for span in spans {
                        let start = clamp_char_boundary(line_text, span.start_byte);
                        let end = clamp_char_boundary(line_text, span.end_byte);
                        if start > last_end {
                            runs.push(canvas_text::make_run(
                                &line_text[last_end..start],
                                &font,
                                theme.foreground,
                                false,
                                false,
                            ));
                        }
                        if end > start {
                            runs.push(canvas_text::make_run(
                                &line_text[start..end],
                                &font,
                                Highlighter::color_for(span.kind),
                                span.kind == TokenKind::Comment,
                                false,
                            ));
                        }
                        last_end = end;
                    }
                    if last_end < line_text.len() {
                        runs.push(canvas_text::make_run(
                            &line_text[last_end..],
                            &font,
                            theme.foreground,
                            false,
                            false,
                        ));
                    }
                    let row_text: String = line_text
                        .chars()
                        .skip(self.session.workspace.scroll_left)
                        .collect();
                    shaped_lines.push(
                        self.shaped_line_cache
                            .get_or_shape(window, *row, &row_text, &runs, &font, font_size),
                    );
                }
                let tabs = tab_bar::render_tab_bar(
                    &self.session.workspace.buffers,
                    self.session.workspace.active_buffer,
                    &theme,
                    cx,
                );
                let dirty_mark = if dirty { " [+]" } else { "" };
                let mut status_text = format!(
                    "{dirty_mark} {} | Ln {}, Col {} | {}",
                    buf_title,
                    cursor_pos.line + 1,
                    cursor_pos.col + 1,
                    language_str
                );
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
                let search_pattern_str = search_pattern.unwrap_or("");
                let search_info = view_layout::search_match_info(
                    &line_texts,
                    line_count,
                    search_pattern_str,
                    cursor_pos,
                );
                status_text.push_str(&search_info.unwrap_or_default());
                view_layout::main_panel(
                    &self.session.workspace,
                    &theme,
                    cx,
                    tabs,
                    visible_lines,
                    cursor_pos,
                    self.session.selection,
                    self.session.vim.mode,
                    cursor_visible,
                    line_count,
                    self.cell_h,
                    self.screen_rows,
                    shaped_lines,
                    &status_text,
                    status_msg,
                    &mode_label,
                    mode_color,
                    search_pattern,
                    window,
                )
            }
            None => view_layout::home_panel(&self.session.workspace, &theme, cx),
        };

        // Outer frame: unified floating 3-panel shell (always rendered).
        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .size_full()
            .bg(Background::from(gpui::rgb(theme.bg_canvas_frame)))
            .p(px(6.0))
            .gap(px(6.0))
            .flex()
            .flex_row()
            .min_h_0()
            .child(activity_rail::render_activity_rail(
                view_layout::rail_active(&self.session.vim.mode),
                &theme,
                cx,
            ))
            .child(if self.session.workspace.sidebar_open {
                view_layout::explorer_panel(
                    &self.session.workspace,
                    self.session.explorer.as_ref(),
                    self.session.vim.mode,
                    &theme,
                    cx,
                )
            } else {
                div()
            })
            .child(main_panel)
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
            .child(if matches!(self.session.vim.mode, Mode::FilePicker) {
                overlays::render_file_picker(
                    window,
                    &self.session.vim,
                    &self.session.workspace,
                    &theme,
                    cx,
                )
            } else {
                div()
            })
            .child(if matches!(self.session.vim.mode, Mode::LiveGrep) {
                overlays_grep::render_grep(
                    window,
                    self.session
                        .grep
                        .as_ref()
                        .expect("grep open in LiveGrep mode"),
                    &self.session.workspace,
                    &theme,
                    cx,
                )
            } else {
                div()
            })
    }
}
