use crate::{
    activity_rail, canvas_painting, canvas_row, canvas_text, minimap, overlays, overlays_grep,
    tab_bar, view::EditorView, view_layout,
};
use gpui::{
    Background, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    ShapedLine, Styled, Window, div, px,
};
use meow_core::{Mode, TokenKind, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;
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
        let Some(s) = self.snapshot(window) else {
            return view_layout::home_panel(&self.session.workspace, &theme, cx);
        };
        let highlighter = Highlighter::default();
        let scroll_left = self.session.workspace.scroll_left;
        let wrap = self.session.workspace.wrap;
        let effective_scroll_left = if wrap { 0 } else { scroll_left };
        let win_bounds = window.bounds();
        let win_w = win_bounds.size.width.to_f64() as f32;
        let (cell_w_measured, _cell_h) = canvas_painting::measure_cell_metrics(
            window,
            win_w,
            win_bounds.size.height.to_f64() as f32,
        );
        let gutter_w = canvas_painting::LINE_NUMBER_WIDTH;
        let sidebar_w = if self.session.workspace.sidebar_open {
            crate::sidebar::SIDEBAR_WIDTH + 6.0
        } else {
            0.0
        };
        let show_minimap = win_w > 960.0 && self.session.workspace.minimap;
        let minimap_w = if show_minimap { 56.0 } else { 0.0 };
        let avail_w =
            (win_w - 12.0 - 44.0 - 6.0 - sidebar_w - minimap_w - gutter_w - 24.0).max(40.0);
        let max_cols = if wrap {
            ((avail_w / cell_w_measured).floor() as usize).max(20)
        } else {
            0
        };
        let highlighted: Vec<(usize, String, Vec<meow_core::HighlightSpan>)> = s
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
        let visual_rows =
            canvas_row::build_visual_rows(&highlighted, wrap, max_cols, effective_scroll_left);
        let font = gpui::font(theme.code_font.clone());
        let mut shaped_lines: Vec<ShapedLine> = Vec::with_capacity(visual_rows.len());
        for row in visual_rows.iter() {
            let mut runs: Vec<gpui::TextRun> = Vec::new();
            let mut last_end = 0;
            for span in &row.spans {
                let start = clamp_char_boundary(&row.text, span.start_byte);
                let end = clamp_char_boundary(&row.text, span.end_byte);
                if start > last_end {
                    runs.push(canvas_text::make_run(
                        &row.text[last_end..start],
                        &font,
                        theme.foreground,
                        false,
                        false,
                    ));
                }
                if end > start {
                    runs.push(canvas_text::make_run(
                        &row.text[start..end],
                        &font,
                        Highlighter::color_for(span.kind),
                        span.kind == TokenKind::Comment,
                        false,
                    ));
                }
                last_end = end;
            }
            if last_end < row.text.len() {
                runs.push(canvas_text::make_run(
                    &row.text[last_end..],
                    &font,
                    theme.foreground,
                    false,
                    false,
                ));
            }
            shaped_lines.push(self.shaped_line_cache.get_or_shape(
                window,
                s.buffer_id,
                s.revision,
                row.logical_line,
                row.start_char,
                row.end_char,
                &row.text,
                &runs,
                gpui::px(canvas_painting::FONT_SIZE),
            ));
        }
        let tabs = tab_bar::render_tab_bar(
            &self.session.workspace.buffers,
            self.session.workspace.active_buffer,
            &theme,
            cx,
        );
        let mut status_text = format!(
            "{} {} | Ln {}, Col {} | {}",
            if s.dirty { " [+]" } else { "" },
            s.title,
            s.cursor_pos.line + 1,
            s.cursor_pos.col + 1,
            s.language_str
        );
        let search_pattern = match self.session.vim.mode {
            meow_core::Mode::Search { .. } => (!self.session.vim.search_buf.is_empty())
                .then_some(self.session.vim.search_buf.as_str()),
            _ => self
                .session
                .vim
                .last_search
                .as_ref()
                .map(|(p, _)| p.as_str()),
        };
        let line_sigs: Vec<(f32, Option<u32>)> = self
            .get_buffer()
            .map(|buf| {
                minimap::compute_line_sigs(
                    s.line_count,
                    buf,
                    &self.session.workspace.highlighter,
                    s.language,
                )
            })
            .unwrap_or_default();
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
        let main_panel = view_layout::main_panel(
            &self.session.workspace,
            &theme,
            cx,
            tabs,
            visual_rows,
            effective_scroll_left,
            s.cursor_pos,
            self.session.selection,
            self.session.vim.mode,
            cursor_visible,
            s.line_count,
            self.cell_h,
            self.screen_rows,
            shaped_lines,
            &s.title,
            s.dirty,
            &search_info,
            s.cursor_pos.line + 1,
            s.cursor_pos.col + 1,
            s.language,
            self.font_size,
            status_msg,
            &mode_label,
            mode_color,
            search_pattern,
            window,
            &line_sigs,
        );
        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::handle_mouse_down))
            .on_mouse_move(cx.listener(Self::handle_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::handle_mouse_up))
            .relative()
            .size_full()
            .bg(Background::from(gpui::rgb(theme.bg_app)))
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
                    self.is_grep_searching,
                )
            } else {
                div()
            })
            .child(if self.theme_picker_open {
                crate::theme::render_theme_picker(
                    &self.theme_engine,
                    cx,
                    self.theme_picker_selected,
                    &self.theme_picker_filter,
                )
            } else {
                div()
            })
    }
}
