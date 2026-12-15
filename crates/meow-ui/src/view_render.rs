use gpui::{
    Background, Context, InteractiveElement, IntoElement, ParentElement, Render, ShapedLine,
    Styled, Window, div, px,
};
use meow_core::{BufferId, Language, Mode, Position, TokenKind, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;

use crate::{
    activity_rail, canvas_painting, canvas_text, overlays, overlays_grep, tab_bar,
    view::EditorView, view_layout,
};

struct BufferSnapshot {
    title: String,
    language_str: String,
    cursor_pos: Position,
    dirty: bool,
    buffer_id: BufferId,
    revision: usize,
    language: Language,
    line_count: usize,
    visible_texts: Vec<(usize, String)>,
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }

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

        // Copy out buffer data under a temporary borrow; owned snapshot frees `self` for mutable cache borrows.
        let snapshot = self.get_buffer().map(|buf| {
            let scroll_top = self.session.workspace.scroll_top;
            let line_count = buf.line_count();
            let visible_texts: Vec<(usize, String)> = (0..self.screen_rows)
                .map(|i| scroll_top + i)
                .take_while(|&row| row < line_count)
                .map(|row| (row, buf.line_str(row).unwrap_or_default()))
                .collect();
            BufferSnapshot {
                title: buf.title().to_string(),
                language_str: match buf.language {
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
                cursor_pos: buf.cursor_position(),
                dirty: buf.dirty,
                buffer_id: buf.id,
                revision: buf.revision,
                language: buf.language,
                line_count,
                visible_texts,
            }
        });
        let main_panel = match snapshot {
            Some(s) => {
                let highlighter = Highlighter::default();
                let scroll_left = self.session.workspace.scroll_left;
                // Highlight only the visible viewport lines via the cache.
                let visible_lines: Vec<(usize, String, Vec<meow_core::HighlightSpan>)> = s
                    .visible_texts
                    .iter()
                    .map(|(row, text)| {
                        let spans = self.syntax_cache.get_or_highlight_line(
                            s.buffer_id,
                            s.revision,
                            s.language,
                            *row,
                            text,
                            &highlighter,
                        );
                        (*row, text.clone(), spans)
                    })
                    .collect();
                let font = gpui::font(theme.code_font.clone());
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
                    let row_text: String = line_text.chars().skip(scroll_left).collect();
                    shaped_lines.push(self.shaped_line_cache.get_or_shape(
                        window,
                        s.buffer_id,
                        s.revision,
                        scroll_left,
                        *row,
                        &row_text,
                        &runs,
                        font_size,
                    ));
                }
                let tabs = tab_bar::render_tab_bar(
                    &self.session.workspace.buffers,
                    self.session.workspace.active_buffer,
                    &theme,
                    cx,
                );
                let dirty_mark = if s.dirty { " [+]" } else { "" };
                let mut status_text = format!(
                    "{dirty_mark} {} | Ln {}, Col {} | {}",
                    s.title,
                    s.cursor_pos.line + 1,
                    s.cursor_pos.col + 1,
                    s.language_str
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
                // Zero-cost search match count: skip when no pattern.
                let search_info = match search_pattern {
                    Some(pattern) if !pattern.is_empty() => {
                        let cached = self
                            .search_match_cache
                            .get(
                                s.buffer_id,
                                s.revision,
                                pattern,
                                s.cursor_pos.line,
                                s.cursor_pos.col,
                            )
                            .map(|info| info.to_string());
                        match cached {
                            Some(info) => info,
                            None => {
                                let info = view_layout::search_match_info(
                                    self.get_buffer().unwrap(),
                                    s.line_count,
                                    pattern,
                                    s.cursor_pos,
                                );
                                self.search_match_cache.set(
                                    s.buffer_id,
                                    s.revision,
                                    pattern.to_string(),
                                    s.cursor_pos.line,
                                    s.cursor_pos.col,
                                    info.clone(),
                                );
                                info.unwrap_or_default()
                            }
                        }
                    }
                    _ => String::new(),
                };
                status_text.push_str(&search_info);
                view_layout::main_panel(
                    &self.session.workspace,
                    &theme,
                    cx,
                    tabs,
                    visible_lines,
                    s.cursor_pos,
                    self.session.selection,
                    self.session.vim.mode,
                    cursor_visible,
                    s.line_count,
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
                    self.session.grep.as_ref(),
                    &self.session.workspace,
                    &theme,
                    cx,
                )
            } else {
                div()
            })
    }
}
