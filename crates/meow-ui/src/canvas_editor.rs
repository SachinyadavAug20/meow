use gpui::{Bounds, Pixels, ShapedLine, Window, px};

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use meow_core::{Mode, Position, Selection};
use meow_engine::git_gutter::GitLineChange;
use meow_engine::lsp_state::EngineDiagnostic;

use crate::canvas_brackets::paint_matching_brackets;
use crate::canvas_cursor::{find_cursor_row_idx, row_x_for_col};
use crate::canvas_cursor_paint::paint_cursor;
use crate::canvas_diagnostics::{paint_diagnostic_underlines, paint_gutter_diagnostics};
use crate::canvas_gutter::{
    paint_active_line_highlight, paint_git_gutter_indicators, paint_gutter_line_numbers,
};
use crate::canvas_painting::{LEFT_PAD, TOP_PAD, paint_column_ruler, paint_quad};
use crate::canvas_row::CanvasRow;
use crate::canvas_search::paint_search_highlights;
use crate::canvas_selection::paint_selection;
use crate::canvas_word_occurrences::paint_word_occurrences_if_applicable;
use crate::theme::Theme;

/// Paint the text area for one frame.
/// `visible_lines` is one entry per screen row (visual row).
#[derive(Clone)]
pub struct EditorCanvas {
    pub theme: Theme,
}
impl EditorCanvas {
    pub fn new(theme: Theme) -> Self {
        Self { theme }
    }

    /// Paint the text area for one frame.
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
        column_ruler: Option<usize>,
        word_occurrences: &[(usize, usize, usize)],
    ) {
        let origin_x = bounds.origin.x.to_f64() as f32;
        let origin_y = bounds.origin.y.to_f64() as f32;
        let w = bounds.size.width.to_f64() as f32;
        let h = bounds.size.height.to_f64() as f32;
        let theme = &self.theme;
        let gutter_x = origin_x;
        // Auto-scale gutter width to fit the largest line number (Neovim
        // behavior: grows as the file gets longer, never clips).
        let digits = line_count.to_string().len().max(4);
        let gutter_w = (digits as f32 + 1.0) * cell_w + 8.0;

        // Horizontal scroll offset (in columns). When wrapping is on the UI
        // layer keeps `scroll_left` at 0, so this term vanishes and lines wrap
        // instead of scrolling horizontally.
        let scroll_left_px = scroll_left as f32 * cell_w;
        let code_x = origin_x + gutter_w + LEFT_PAD - scroll_left_px;

        // Background.
        paint_quad(window, bounds, theme.background);

        // Gutter background.
        paint_quad(
            window,
            Bounds::new(
                gpui::point(px(gutter_x), px(origin_y)),
                gpui::size(px(gutter_w), px(h)),
            ),
            theme.gutter_bg,
        );

        // Gutter / code separator.
        paint_quad(
            window,
            Bounds::new(
                gpui::point(px(gutter_x + gutter_w), px(origin_y)),
                gpui::size(px(1.0), px(h)),
            ),
            theme.border,
        );

        // Cursor row (for cursorline, cursor paint, brackets).
        let cursor_row_idx = find_cursor_row_idx(visible_lines, cursor_pos);
        let cursor_row = cursor_row_idx.map(|i| &visible_lines[i]);

        // Active line highlight: tint + 2px accent bar on gutter.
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

        // Selection highlight across wrapped visual rows.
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

        // Search match highlights.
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

        // Word-under-cursor occurrence highlights (no search pattern, no selection).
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

        // Matching bracket highlight.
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

        // Column ruler guide (Alt+R).
        paint_column_ruler(
            window,
            column_ruler.unwrap_or(0),
            code_x,
            cell_w,
            origin_y,
            h,
            theme,
        );

        // Gutter line numbers: first segment only (continuation rows blank).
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

        // Live git diff gutter indicators on the right edge of the gutter.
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

        // Syntax-highlighted text rows.
        crate::canvas_painting::paint_text_rows(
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

        // Diagnostic underlines + gutter indicators.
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

        // Cursor.
        if let Some(idx) = cursor_row_idx {
            let row = &visible_lines[idx];
            let (cursor_x, cursor_w) =
                row_x_for_col(code_x, row, shaped_lines.get(idx), cursor_pos.col, cell_w);
            let cursor_y = origin_y + TOP_PAD + (idx as f32) * cell_h;
            paint_cursor(
                window,
                cx,
                cursor_x,
                cursor_y,
                cursor_w,
                cell_h,
                crate::canvas_painting::FONT_SIZE,
                vim_mode,
                cursor_visible,
                line_count,
                cursor_row,
                cursor_pos,
                theme,
                font,
            );
        }
    }
}
