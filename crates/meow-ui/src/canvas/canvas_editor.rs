use gpui::{Bounds, Pixels, ShapedLine, Window, px};

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use meow_core::{Mode, Position, Selection};
use meow_engine::git_gutter::GitLineChange;
use meow_engine::lsp_state::EngineDiagnostic;

use crate::canvas::canvas_brackets::paint_matching_brackets;
use crate::canvas::canvas_cursor::find_cursor_row_idx;
use crate::canvas::canvas_diagnostics::{paint_diagnostic_underlines, paint_gutter_diagnostics};
use crate::canvas::canvas_gutter::{
    paint_active_line_highlight, paint_git_gutter_indicators, paint_gutter_line_numbers,
};
use crate::canvas::canvas_painting::{
    LEFT_PAD, TOP_PAD, paint_column_ruler, paint_inlay_hint, paint_quad,
};
use crate::canvas::canvas_row::CanvasRow;
use crate::canvas::canvas_search::paint_search_highlights;
use crate::canvas::canvas_selection::paint_selection;
use crate::canvas::canvas_word_occurrences::paint_word_occurrences_if_applicable;
use crate::theme::Theme;

#[derive(Clone)]
pub struct EditorCanvas {
    pub theme: Theme,
}
impl EditorCanvas {
    pub fn new(theme: Theme) -> Self {
        Self { theme }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn paint(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut gpui::App,
        cell_w: f32,
        cell_h: f32,
        font: &gpui::Font,
        visible_lines: &[CanvasRow],
        shaped_lines: &[ShapedLine],
        cursor_pos: Position,
        selection: Selection,
        scroll_top: usize,
        vim_mode: Mode,
        cursor_visible: bool,
        line_count: usize,
        scroll_left: usize,
        show_relative: bool,
        show_line_numbers: bool,
        search_pattern: Option<&str>,
        diagnostics: &[EngineDiagnostic],
        git_changes: &HashMap<PathBuf, HashMap<usize, GitLineChange>>,
        active_path: Option<&Path>,
        rulers: &[usize],
        word_occurrences: &[(usize, usize, usize)],
        editor_active: bool,
        inlay_hints: &[meow_lsp::types::LspInlayHint],
        settings_inlay_hints: bool,
    ) {
        let origin_x = bounds.origin.x.to_f64() as f32;
        let origin_y = bounds.origin.y.to_f64() as f32;
        let w = bounds.size.width.to_f64() as f32;
        let h = bounds.size.height.to_f64() as f32;
        let theme = &self.theme;
        let gutter_x = origin_x;
        let digits = line_count.to_string().len().max(4);
        let gutter_w = (digits as f32 + 1.0) * cell_w + 8.0;

        let scroll_left_px = scroll_left as f32 * cell_w;
        let code_x = origin_x + gutter_w + LEFT_PAD - scroll_left_px;

        paint_quad(window, bounds, theme.background);

        paint_quad(
            window,
            Bounds::new(
                gpui::point(px(gutter_x), px(origin_y)),
                gpui::size(px(gutter_w), px(h)),
            ),
            theme.gutter_bg,
        );

        paint_quad(
            window,
            Bounds::new(
                gpui::point(px(gutter_x + gutter_w), px(origin_y)),
                gpui::size(px(1.0), px(h)),
            ),
            theme.border,
        );

        let cursor_row_idx = find_cursor_row_idx(visible_lines, cursor_pos);

        paint_active_line_highlight(
            window,
            cursor_row_idx,
            visible_lines,
            cursor_pos,
            origin_y,
            cell_h,
            h,
            code_x,
            gutter_x,
            gutter_w,
            w,
            LEFT_PAD,
            theme,
        );

        paint_selection(
            window,
            visible_lines,
            shaped_lines,
            origin_x,
            origin_y,
            cell_w,
            cell_h,
            w,
            h,
            code_x,
            vim_mode,
            selection,
            theme,
        );

        if let Some(pattern) = search_pattern {
            paint_search_highlights(
                window,
                visible_lines,
                shaped_lines,
                cursor_pos,
                pattern,
                code_x,
                cell_w,
                cell_h,
                origin_y,
                scroll_top,
                h,
                theme,
            );
        }

        paint_word_occurrences_if_applicable(
            window,
            visible_lines,
            shaped_lines,
            word_occurrences,
            code_x,
            cell_w,
            cell_h,
            origin_y,
            h,
            theme,
            search_pattern,
            selection,
        );

        if settings_inlay_hints && !inlay_hints.is_empty() {
            let mut y = origin_y;
            for line in visible_lines.iter() {
                for p in
                    crate::inlay_hints::hints_for_line(&line.text, inlay_hints, y, code_x, cell_w)
                {
                    paint_inlay_hint(window, p.x, p.y, cell_h, &p.label, theme);
                }
                y += cell_h;
            }
        }

        paint_matching_brackets(
            window,
            cursor_pos,
            vim_mode,
            visible_lines,
            shaped_lines,
            code_x,
            cell_w,
            cell_h,
            origin_y,
            scroll_top,
            h,
            theme,
        );

        for &column in rulers {
            paint_column_ruler(window, column, code_x, cell_w, origin_y, h, theme);
        }

        paint_gutter_line_numbers(
            window,
            cx,
            visible_lines,
            cursor_pos,
            show_relative,
            show_line_numbers,
            origin_y,
            cell_h,
            h,
            gutter_x,
            gutter_w,
            cell_w,
            theme,
        );

        if let Some(path) = active_path {
            paint_git_gutter_indicators(
                window,
                visible_lines,
                git_changes,
                path,
                origin_y,
                cell_h,
                h,
                gutter_x,
                gutter_w,
                theme,
            );
        }

        crate::canvas::canvas_painting::paint_text_rows(
            window,
            cx,
            visible_lines,
            shaped_lines,
            code_x,
            cell_w,
            cell_h,
            origin_y,
            TOP_PAD,
            h,
            font,
            cursor_row_idx,
            theme,
        );

        paint_diagnostic_underlines(
            window,
            visible_lines,
            shaped_lines,
            code_x,
            cell_w,
            cell_h,
            origin_y,
            h,
            theme,
            diagnostics,
        );
        paint_gutter_diagnostics(
            window,
            visible_lines,
            gutter_x,
            origin_y,
            cell_h,
            h,
            theme,
            diagnostics,
        );

        crate::canvas::canvas_cursor::paint_editor_cursor(
            window,
            cx,
            visible_lines,
            shaped_lines,
            cursor_pos,
            cell_w,
            cell_h,
            code_x,
            origin_y,
            line_count,
            vim_mode,
            cursor_visible,
            theme,
            font,
            editor_active,
        );
    }
}
