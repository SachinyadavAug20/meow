use crate::{canvas, canvas_row, canvas_text, minimap, minimap_layout, view::EditorView};
use gpui::{
    Context, Div, InteractiveElement, MouseButton, ParentElement, ShapedLine, Styled, Window, div,
};
use meow_core::word_occurrences::{find_visible_occurrences, word_at_cursor};
use meow_core::{TokenKind, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;
use std::collections::HashSet;

impl EditorView {
    /// Build the code editor canvas as a `flex_1` content block (Code mode, or
    /// the left half of Split mode). Optionally appends the minimap on the
    /// right edge.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_editor_canvas(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &crate::theme::Theme,
        s: &crate::view::BufferSnapshot,
        cursor_visible: bool,
        scroll_left: usize,
        max_cols: usize,
        show_minimap: bool,
    ) -> Div {
        let highlighter = Highlighter::default();
        // Build a set of hidden (folded) line numbers so collapsed fold
        // ranges are skipped during rendering.
        let hidden_lines: HashSet<usize> = {
            let mut hs = std::collections::HashSet::new();
            if let Some(ranges) = self.active_fold_ranges() {
                let state = self.folds.state_for(
                    self.session
                        .workspace
                        .active_buffer()
                        .map(|b| b.id.0 as usize)
                        .unwrap_or(0),
                );
                for r in &ranges {
                    if state.collapsed.contains(&r.start_line) {
                        for ln in (r.start_line + 1)..r.end_line {
                            hs.insert(ln);
                        }
                    }
                }
            }
            hs
        };
        let highlighted: Vec<(usize, String, Vec<meow_core::HighlightSpan>)> = s
            .visible_texts
            .iter()
            .filter(|(row, _)| !hidden_lines.contains(row))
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
            self.session.workspace.wrap,
            max_cols,
            scroll_left,
        );

        // Word-under-cursor occurrence highlights: only when enabled, no
        // search pattern is active, and no selection is present.
        let word_occurrences: Vec<(usize, usize, usize)> = if self.show_word_occurrences
            && self.find_replace.query.is_empty()
            && self.session.selection.is_empty()
        {
            compute_word_occurrences(self)
        } else {
            Vec::new()
        };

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
        let mut editor_area = div()
            .flex()
            .flex_row()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .w_full()
            .child(canvas::render_canvas(canvas::CanvasProps {
                visible_lines: visual_rows,
                shaped_lines,
                cursor_pos: s.cursor_pos,
                selection: self.session.selection,
                scroll_top: self.session.workspace.scroll_top,
                vim_mode: self.session.vim.mode,
                cursor_visible,
                line_count: s.line_count,
                scroll_left,
                show_relative: self.session.workspace.show_relative_numbers,
                show_line_numbers: self.session.workspace.number,
                theme: theme.clone(),
                // Live search highlights: the find/replace overlay query takes
                // priority, falling back to the active Vim `/` search buffer.
                search_pattern: if self.find_replace_open && !self.find_replace.query.is_empty() {
                    Some(self.find_replace.query.clone())
                } else if !self.session.vim.search_buf.is_empty() {
                    Some(self.session.vim.search_buf.clone())
                } else {
                    None
                },
                font,
                font_size: self.font_size,
                line_height: self.line_height,
                editor_active: self.editor_has_focus(),
                diagnostics: self
                    .get_buffer()
                    .and_then(|buf| buf.path.as_ref())
                    .map(|path| self.session.lsp_state.diagnostics_for(path).to_vec())
                    .unwrap_or_default(),
                git_changes: self.git_gutter.git_changes.clone(),
                active_path: self
                    .get_buffer()
                    .and_then(|buf| buf.path.as_deref())
                    .map(|p| p.to_path_buf()),
                column_ruler: self.column_ruler,
                word_occurrences,
                canvas_hitbox: self.canvas_hitbox.clone(),
            }));
        editor_area = editor_area.on_mouse_down(
            MouseButton::Left,
            cx.listener(EditorView::handle_mouse_down),
        );
        if show_minimap {
            let line_sigs = match self.minimap_cache.sigs_for(s.buffer_id, s.revision) {
                Some(sigs) => sigs,
                None => match self.get_buffer() {
                    Some(buf) => {
                        let sigs = minimap_layout::compute_line_sigs(
                            s.line_count,
                            buf,
                            &self.session.workspace.highlighter,
                            s.language,
                        );
                        self.minimap_cache.set_sigs(s.buffer_id, s.revision, sigs);
                        self.minimap_cache
                            .sigs_for(s.buffer_id, s.revision)
                            .unwrap_or(&[])
                    }
                    None => &[],
                },
            };
            editor_area = editor_area.child(minimap::render_minimap(
                s.line_count,
                self.session.workspace.scroll_top,
                self.screen_rows,
                s.cursor_pos.line,
                line_sigs,
                theme,
                cx,
            ));
        }
        editor_area
    }
}

/// Compute visible whole-word occurrences of the cursor's word for occurrence
/// highlighting. Returns empty when no buffer, no cursor word, or the word is
/// too short.
fn compute_word_occurrences(view: &EditorView) -> Vec<(usize, usize, usize)> {
    let Some(buf) = view.session.workspace.active_buffer() else {
        return Vec::new();
    };
    let cursor = buf.cursor_position();
    let line_text = buf.line_str(cursor.line).unwrap_or_default();
    let word = match word_at_cursor(&line_text, cursor.col) {
        Some((w, _, _)) => w,
        None => return Vec::new(),
    };
    // Scan all buffer lines for whole-word matches of the cursor's word,
    // capped at 200. `paint_word_occurrences` intersects with visible rows.
    let line_texts: Vec<String> = (0..buf.line_count())
        .filter_map(|l| buf.line_str(l))
        .collect();
    let line_refs: Vec<&str> = line_texts.iter().map(|s| s.as_str()).collect();
    find_visible_occurrences(&line_refs, word, 200)
}
