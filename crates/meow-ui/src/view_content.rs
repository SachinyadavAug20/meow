use crate::{
    canvas_painting, canvas_row, canvas_text, minimap, tab_bar, view::EditorView, view_layout,
};
use gpui::{Context, Div, ShapedLine, Window};
use meow_core::{TokenKind, buffer_kind::PreviewMode, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;

impl EditorView {
    /// Build the main-panel content: the editor canvas when a buffer is active,
    /// otherwise the Home Screen.
    ///
    /// `win_w` and `cell_w_measured` are derived from the window bounds in
    /// [`EditorView::render`] and passed in so this helper stays pure over the
    /// snapshot/mode state.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn editor_or_home_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &crate::theme::Theme,
        win_w: f32,
        cell_w_measured: f32,
        mode_label: &str,
        mode_color: u32,
        cursor_visible: bool,
        status_msg: &str,
    ) -> Div {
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
        let max_cols = if self.session.workspace.wrap {
            ((avail_w / cell_w_measured).floor() as usize).max(20)
        } else {
            0
        };

        match self.snapshot(window) {
            Some(s) => {
                // Non-editable non-text buffers (Image / Svg / Pdf / Binary)
                // render a dedicated preview view instead of the text canvas.
                if !s.kind.is_editable() {
                    return self.render_preview_content(window, cx, theme, &s);
                }
                // Editable text buffers (Text / Markdown / Mermaid) in
                // Preview/Split mode render a rich preview instead of raw text.
                if s.preview_mode != PreviewMode::Code {
                    return self.render_text_preview(window, cx, theme, &s);
                }
                let highlighter = Highlighter::default();
                let scroll_left = self.session.workspace.scroll_left;
                let wrap = self.session.workspace.wrap;
                let effective_scroll_left = if wrap { 0 } else { scroll_left };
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
                let visual_rows = canvas_row::build_visual_rows(
                    &highlighted,
                    wrap,
                    max_cols,
                    effective_scroll_left,
                );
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
                                theme.syntax_color(span.kind),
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
                        gpui::px(self.font_size),
                    ));
                }
                let tabs = tab_bar::render_tab_bar(
                    &self.session.workspace.buffers,
                    self.session.workspace.active_buffer,
                    &self.git_status,
                    theme,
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
                let line_sigs: &[(f32, Option<u32>)] =
                    match self.minimap_cache.sigs_for(s.buffer_id, s.revision) {
                        Some(sigs) => sigs,
                        None => {
                            let buf = self
                                .get_buffer()
                                .expect("active buffer for minimap signatures");
                            let sigs = minimap::compute_line_sigs(
                                s.line_count,
                                buf,
                                &self.session.workspace.highlighter,
                                s.language,
                            );
                            self.minimap_cache.set_sigs(s.buffer_id, s.revision, sigs);
                            self.minimap_cache
                                .sigs_for(s.buffer_id, s.revision)
                                .expect("just stored minimap signatures")
                        }
                    };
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
                let theme_name = self
                    .theme_engine
                    .available
                    .iter()
                    .find(|t| t.id == self.theme_engine.active_id())
                    .map(|t| t.name.as_str())
                    .unwrap_or("Theme");
                view_layout::main_panel(
                    &self.session.workspace,
                    theme,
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
                    mode_label,
                    mode_color,
                    search_pattern,
                    window,
                    line_sigs,
                    theme_name,
                )
            }
            None => {
                let theme_name = self
                    .theme_engine
                    .available
                    .iter()
                    .find(|t| t.id == self.theme_engine.active_id())
                    .map(|t| t.name.as_str())
                    .unwrap_or("Theme");
                view_layout::home_panel(&self.session.workspace, theme, cx, theme_name)
            }
        }
    }
}
