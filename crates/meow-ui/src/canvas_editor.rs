use gpui::{Bounds, Pixels, ShapedLine, Window, px};

use meow_core::{Mode, Position, Selection};
use meow_engine::lsp_state::{DiagnosticSeverity, EngineDiagnostic};

use crate::canvas_brackets::paint_matching_brackets;
use crate::canvas_cursor::{find_cursor_row_idx, row_x_for_col};
use crate::canvas_cursor_paint::paint_cursor;
use crate::canvas_gutter::{
    paint_active_line_highlight, paint_gutter_line_numbers,
};
use crate::canvas_painting::{LEFT_PAD, TOP_PAD, paint_quad, paint_row_owned};
use crate::canvas_row::CanvasRow;
use crate::canvas_search::paint_search_highlights;
use crate::theme::Theme;

/// Paint the text area for one frame.
///
/// `visible_lines` is now a list of visual rows (`CanvasRow`): one entry per
/// screen row. When soft wrapping is on, a logical line expands into multiple
/// visual rows; when off there is exactly one row per logical line.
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
    pub fn paint(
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

        // Find the visual row that contains the cursor (for the cursorline
        // highlight, cursor paint, and bracket highlight).
        let cursor_row_idx = find_cursor_row_idx(visible_lines, cursor_pos);
        let cursor_row = cursor_row_idx.map(|i| &visible_lines[i]);

        // Active line highlight: background tint across the code width plus a
        // 2px accent bar on the gutter's left edge. Painted even on blank
        // lines so the cursor line is always visible.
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
        if !selection.is_empty() {
            let sel_start = selection.start();
            let sel_end = selection.end();
            // `VisualLine` selects the whole logical line (including its
            // newline); in `Visual` a line's newline counts as selected once
            // the line lies strictly before the end line, or for empty lines
            // anywhere in the selected range (Neovim/Zed style).
            let is_visual_line = matches!(vim_mode, Mode::VisualLine);
            for (i, row) in visible_lines.iter().enumerate() {
                let l = row.logical_line;
                if l < sel_start.line || l > sel_end.line {
                    continue;
                }
                let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
                if row_y < origin_y || row_y >= origin_y + h {
                    continue;
                }
                let is_empty_line = row.end_char == row.start_char;
                let newline_inside =
                    l < sel_end.line || (is_empty_line && l >= sel_start.line && l <= sel_end.line);
                // Char range of the selection on this logical line.
                let line_sel_start = if l == sel_start.line {
                    sel_start.col
                } else {
                    0
                };
                let line_sel_end = if l == sel_end.line {
                    sel_end.col
                } else {
                    row.end_char
                };
                let overlap_start = row.start_char.max(line_sel_start);
                let overlap_end = row.end_char.min(line_sel_end);
                // In VisualLine mode the highlight spans the full visible row
                // width (code_x to canvas right edge), including blank lines
                // inside the selection — Neovim behavior. Charwise Visual
                // stays tight to glyph bounds.
                let x_start = if is_visual_line {
                    code_x
                } else {
                    let (x, _) =
                        row_x_for_col(code_x, row, shaped_lines.get(i), overlap_start, cell_w);
                    x
                };
                let x_end = if is_visual_line {
                    origin_x + w
                } else if newline_inside {
                    // Paint through the newline cell so empty / full lines are
                    // unmistakably highlighted.
                    let (_x, w) = row_x_for_col(
                        code_x,
                        row,
                        shaped_lines.get(i),
                        row.end_char.saturating_add(1),
                        cell_w,
                    );
                    _x + w
                } else {
                    let (x, _) =
                        row_x_for_col(code_x, row, shaped_lines.get(i), overlap_end, cell_w);
                    x
                };
                let width = (x_end - x_start).max(0.0);
                if width <= 0.0 {
                    continue;
                }
                paint_quad(
                    window,
                    Bounds::new(
                        gpui::point(px(x_start), px(row_y)),
                        gpui::size(px(width), px(cell_h)),
                    ),
                    theme.bg_selection,
                );
            }
        }

        // Search match highlights.
        if let Some(pattern) = search_pattern {
            paint_search_highlights(
                window,
                visible_lines,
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

        let visible_rows = ((h / cell_h).max(1.0)) as usize;
        // Syntax-highlighted text rows.
        for i in 0..visible_rows {
            if i >= visible_lines.len() {
                break;
            }
            let row = &visible_lines[i];
            let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
            if let Some(shaped) = shaped_lines.get(i)
                && !shaped.text.is_empty()
            {
                let _ = shaped.paint(
                    gpui::point(px(code_x), px(row_y)),
                    gpui::px(cell_h),
                    window,
                    cx,
                );
                continue;
            }
            paint_row_owned(
                window, cx, &row.text, &row.spans, code_x, row_y, cell_w, cell_h, font,
                0, // scroll_left: text is already sliced to the segment
                theme,
            );
        }

        // Diagnostic underlines: paint a crisp underline beneath any visible
        // row that intersects a diagnostic for the active buffer.
        let underline_thickness = 1.5;
        for (i, row) in visible_lines.iter().enumerate() {
            let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
            if row_y < origin_y || row_y >= origin_y + h {
                continue;
            }
            let line_diags: Vec<&EngineDiagnostic> = diagnostics
                .iter()
                .filter(|d| d.line == row.logical_line)
                .collect();
            if line_diags.is_empty() {
                continue;
            }
            // Highest severity on this line determines the underline color.
            let severity = line_diags
                .iter()
                .map(|d| d.severity)
                .max()
                .unwrap_or(DiagnosticSeverity::Hint);
            let color = match severity {
                DiagnosticSeverity::Error => theme.error,
                DiagnosticSeverity::Warning => theme.warning,
                DiagnosticSeverity::Info => theme.accent,
                DiagnosticSeverity::Hint => theme.fg_muted,
            };
            // Underline spans the full text segment of the row.
            let (x_start, _) =
                row_x_for_col(code_x, row, shaped_lines.get(i), row.start_char, cell_w);
            let (_, x_end) = row_x_for_col(
                code_x,
                row,
                shaped_lines.get(i),
                row.end_char.max(1),
                cell_w,
            );
            let width = (x_end - x_start).max(cell_w);
            let baseline_y = row_y + cell_h - 2.0;
            paint_quad(
                window,
                Bounds::new(
                    gpui::point(px(x_start), px(baseline_y)),
                    gpui::size(px(width), px(underline_thickness)),
                ),
                color,
            );
        }

        // Gutter diagnostic indicator: a 2px vertical bar on the gutter's
        // left edge for any line carrying an Error or Warning.
        for (i, row) in visible_lines.iter().enumerate() {
            if !row.is_first_segment {
                continue;
            }
            let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
            if row_y < origin_y || row_y >= origin_y + h {
                continue;
            }
            let has_error = diagnostics.iter().any(|d| {
                d.line == row.logical_line && d.severity == DiagnosticSeverity::Error
            });
            let has_warning = !has_error
                && diagnostics.iter().any(|d| {
                    d.line == row.logical_line && d.severity == DiagnosticSeverity::Warning
                });
            if !has_error && !has_warning {
                continue;
            }
            let bar_color = if has_error {
                theme.error
            } else {
                theme.warning
            };
            paint_quad(
                window,
                Bounds::new(
                    gpui::point(px(gutter_x), px(row_y)),
                    gpui::size(px(2.0), px(cell_h)),
                ),
                bar_color,
            );
        }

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
