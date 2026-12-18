use gpui::{Bounds, Pixels, ShapedLine, Window, px};

use meow_core::{Mode, Position, Selection};

use crate::canvas_brackets::paint_matching_brackets;
use crate::canvas_cursor::{find_cursor_row_idx, row_x_for_col};
use crate::canvas_cursor_paint::paint_cursor;
use crate::canvas_painting::{
    LEFT_PAD, LINE_NUMBER_WIDTH, TOP_PAD, paint_line_number, paint_quad, paint_quad_rgba,
    paint_row_owned,
};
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
        search_pattern: Option<&str>,
    ) {
        let origin_x = bounds.origin.x.to_f64() as f32;
        let origin_y = bounds.origin.y.to_f64() as f32;
        let w = bounds.size.width.to_f64() as f32;
        let h = bounds.size.height.to_f64() as f32;
        let theme = &self.theme;
        let gutter_x = origin_x;
        let gutter_w = LINE_NUMBER_WIDTH;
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

        // Active line highlight: the visual row containing the cursor. A
        // whisper-quiet white overlay (rgba(255,255,255,0.035)) lightens the
        // cursor line just enough to read as "here" without competing with the
        // syntax colors, plus a crisp 2px Mint indicator bar in the gutter.
        if let Some(idx) = cursor_row_idx {
            let active_y = origin_y + TOP_PAD + (idx as f32) * cell_h;
            if active_y >= origin_y && active_y < origin_y + h {
                paint_quad_rgba(
                    window,
                    Bounds::new(
                        gpui::point(px(code_x), px(active_y)),
                        gpui::size(px(w - gutter_w - LEFT_PAD), px(cell_h)),
                    ),
                    gpui::Rgba {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: 0.035,
                    },
                );
                // Subtle 2px vertical accent bar on the left edge of the
                // active line in the gutter (Zed/VS Code style).
                paint_quad(
                    window,
                    Bounds::new(
                        gpui::point(px(gutter_x), px(active_y)),
                        gpui::size(px(2.0), px(cell_h)),
                    ),
                    theme.accent,
                );
            }
        }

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
                let (x_start, _) =
                    row_x_for_col(code_x, row, shaped_lines.get(i), overlap_start, cell_w);
                let x_end = if is_visual_line || newline_inside {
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

        // Gutter line numbers: paint only on the first segment of each logical
        // line (Neovim behavior — continuation rows leave the gutter blank).
        let visible_rows = ((h / cell_h).max(1.0)) as usize;
        for (i, row) in visible_lines.iter().enumerate().take(visible_rows) {
            if !row.is_first_segment {
                continue;
            }
            let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
            paint_line_number(
                window,
                cx,
                row.logical_line + 1,
                show_relative,
                cursor_pos.line + 1,
                true, // absolute number on the wrapped line's first segment
                gutter_x,
                row_y,
                cell_w,
                theme,
            );
        }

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

        // Cursor.
        if let Some(idx) = cursor_row_idx {
            let row = &visible_lines[idx];
            let (cursor_x, _cursor_w) =
                row_x_for_col(code_x, row, shaped_lines.get(idx), cursor_pos.col, cell_w);
            let cursor_y = origin_y + TOP_PAD + (idx as f32) * cell_h;
            paint_cursor(
                window,
                cx,
                cursor_x,
                cursor_y,
                cell_w,
                cell_h,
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
