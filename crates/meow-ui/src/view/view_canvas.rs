#[path = "../sticky_scroll_ui/mod.rs"]
mod sticky_scroll_ui;
use crate::{
    canvas,
    canvas::canvas_row,
    canvas::canvas_text,
    minimap, minimap_layout, scrollbar,
    view::{CanvasHitBox, EditorView},
};
use gpui::{
    Context, Div, InteractiveElement, MouseButton, ParentElement, ShapedLine, Styled, Window, div,
};
use meow_core::word_occurrences::{find_visible_occurrences, word_at_cursor};
use meow_core::{Mode, Selection, TokenKind, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
pub(crate) struct CanvasPaneOpts {
    pub buffer_idx: usize,
    pub scroll_top: usize,
    pub scroll_left: usize,
    pub max_cols: usize,
    pub cursor_visible: bool,
    pub show_minimap: bool,
    pub editor_active: bool,
    pub is_primary: bool,
    pub hitbox: Rc<Cell<CanvasHitBox>>,
}
impl EditorView {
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
        let opts = CanvasPaneOpts {
            buffer_idx: self.session.workspace.active_buffer,
            scroll_top: self.session.workspace.scroll_top,
            scroll_left,
            max_cols,
            cursor_visible,
            show_minimap,
            editor_active: self.editor_has_focus(),
            is_primary: true,
            hitbox: self.canvas_hitbox.clone(),
        };
        self.render_canvas_for_snapshot(window, cx, theme, s, opts)
    }
    pub(crate) fn render_canvas_for_snapshot(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &crate::theme::Theme,
        s: &crate::view::BufferSnapshot,
        opts: CanvasPaneOpts,
    ) -> Div {
        let highlighter = Highlighter::default();
        let hidden_lines: HashSet<usize> = if opts.is_primary {
            self.collapsed_lines_for(s.buffer_id.0 as usize)
        } else {
            HashSet::new()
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
            opts.max_cols,
            opts.scroll_left,
        );
        let word_occurrences = if opts.is_primary
            && self.show_word_occurrences
            && !crate::view::view_status_meta::active_buffer_large(self)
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
            let theme_sig =
                theme.foreground ^ theme.accent.rotate_left(7) ^ theme.background.rotate_left(13);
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
                theme_sig,
            ));
        }
        let buf_path = self
            .session
            .workspace
            .buffers
            .get(opts.buffer_idx)
            .and_then(|b| b.path.clone());
        let diagnostics = buf_path
            .as_ref()
            .map(|p| self.session.lsp_state.diagnostics_for(p).to_vec())
            .unwrap_or_default();
        let selection = if opts.editor_active {
            self.session.selection
        } else {
            Selection::caret(s.cursor_pos)
        };
        let vim_mode = if opts.editor_active {
            self.session.vim.mode
        } else {
            Mode::Normal
        };
        let search_pattern = if !opts.is_primary && !opts.editor_active {
            None
        } else if self.find_replace_open && !self.find_replace.query.is_empty() {
            Some(self.find_replace.query.clone())
        } else if !self.session.vim.search_buf.is_empty() {
            Some(self.session.vim.search_buf.clone())
        } else {
            None
        };
        let mut canvas_pane = div()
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
                selection,
                scroll_top: opts.scroll_top,
                vim_mode,
                cursor_visible: opts.cursor_visible,
                line_count: s.line_count,
                scroll_left: opts.scroll_left,
                show_relative: self.session.workspace.show_relative_numbers,
                show_line_numbers: self.session.workspace.number,
                theme: theme.clone(),
                search_pattern: search_pattern.clone(),
                font,
                font_size: self.font_size,
                line_height: self.line_height,
                editor_active: opts.editor_active,
                diagnostics: diagnostics.clone(),
                git_changes: self.git_gutter.git_changes.clone(),
                active_path: buf_path,
                rulers: self.rulers.clone(),
                word_occurrences,
                sticky_header_h: self.sticky_header_h,
                inlay_hints: self
                    .session
                    .workspace
                    .active_buffer()
                    .and_then(|b| b.path.as_deref())
                    .and_then(|p| self.inlay_hints.get(p))
                    .cloned()
                    .unwrap_or_default(),
                settings_inlay_hints: self.settings_inlay_hints,
                canvas_hitbox: opts.hitbox,
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(EditorView::handle_mouse_down),
            );
        if opts.show_minimap {
            let line_sigs = match self.minimap_cache.sigs_for(s.buffer_id, s.revision) {
                Some(sigs) => sigs,
                None => match self.session.workspace.buffers.get(opts.buffer_idx) {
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
            canvas_pane = canvas_pane.child(minimap::render_minimap(
                s.line_count,
                opts.scroll_top,
                self.screen_rows,
                s.cursor_pos.line,
                line_sigs,
                theme,
                cx,
            ));
        }
        canvas_pane = canvas_pane.child(scrollbar::render_overview_scrollbar(
            theme,
            opts.scroll_top,
            s.line_count,
            self.screen_rows,
            self.cell_h,
            s.cursor_pos.line,
            &diagnostics,
            &s.visible_texts,
            search_pattern.as_deref(),
            cx,
        ));
        sticky_scroll_ui::wrap_with_sticky_headers(self, cx, theme, self.line_height, canvas_pane)
    }
    fn collapsed_lines_for(&mut self, buf_id: usize) -> HashSet<usize> {
        let mut hs = HashSet::new();
        if let Some(ranges) = self.active_fold_ranges() {
            let state = self.folds.state_for(buf_id);
            for r in &ranges {
                if state.collapsed.contains(&r.start_line) {
                    for ln in (r.start_line + 1)..r.end_line {
                        hs.insert(ln);
                    }
                }
            }
        }
        hs
    }
}
fn compute_word_occurrences(view: &EditorView) -> Vec<(usize, usize, usize)> {
    let Some(buf) = view.session.workspace.active_buffer() else {
        return Vec::new();
    };
    let word = match word_at_cursor(&buf.line_str(buf.cursor_position().line).unwrap_or_default(), buf.cursor_position().col) {
        Some((w, _, _)) => w,
        None => return Vec::new(),
    };
    find_visible_occurrences(
        &(0..buf.line_count())
            .filter_map(|l| buf.line_str(l))
            .map(|s| s.as_str())
            .collect::<Vec<_>>(),
        word,
        200,
    )
