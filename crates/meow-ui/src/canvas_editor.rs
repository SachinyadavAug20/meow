use gpui::{Bounds, Pixels, ShapedLine, Window, px};

use meow_core::{Mode, Position, Selection};

use crate::canvas_brackets::paint_matching_brackets;
use crate::canvas_painting::{
    LEFT_PAD, LINE_NUMBER_WIDTH, TOP_PAD, paint_cursor, paint_line_number, paint_quad,
    paint_row_owned,
};
use crate::canvas_search::paint_search_highlights;
use crate::theme::Theme;

/// Paint the text area for one frame.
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
        visible_lines: &[(usize, String, Vec<meow_core::HighlightSpan>)],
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
        // Horizontal scroll offset (in columns), subtracted from x positions.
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

        // Active line highlight.
        let active_y = origin_y + TOP_PAD + (cursor_pos.line as f32 - scroll_top as f32) * cell_h;
        if active_y >= origin_y && active_y < origin_y + h {
            paint_quad(
                window,
                Bounds::new(
                    gpui::point(px(code_x), px(active_y)),
                    gpui::size(px(w - gutter_w - LEFT_PAD), px(cell_h)),
                ),
                theme.active_line,
            );
        }
        // Selection highlight.
        if !selection.is_empty() {
            let sel = selection;
            let start = sel.start();
            let end = sel.end();
            for row in start.line..=end.line {
                let row_y = origin_y + TOP_PAD + (row as f32 - scroll_top as f32) * cell_h;
                if row_y < origin_y || row_y >= origin_y + h {
                    continue;
                }
                let x_start = if row == start.line {
                    code_x + start.col as f32 * cell_w
                } else {
                    code_x
                };
                let x_end = if row == end.line {
                    code_x + end.col as f32 * cell_w
                } else {
                    code_x + 2000.0
                };
                paint_quad(
                    window,
                    Bounds::new(
                        gpui::point(px(x_start), px(row_y)),
                        gpui::size(px(x_end - x_start), px(cell_h)),
                    ),
                    theme.selection,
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
            code_x,
            cell_w,
            cell_h,
            origin_y,
            scroll_top,
            h,
            theme,
        );

        // Gutter line numbers.
        let visible_rows = ((h / cell_h).max(1.0)) as usize;
        for (i, (row, _, _)) in visible_lines
            .iter()
            .enumerate()
            .take(visible_rows.min(visible_lines.len()))
        {
            let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
            paint_line_number(
                window,
                cx,
                row + 1,
                show_relative,
                cursor_pos.line + 1,
                *row == cursor_pos.line,
                gutter_x,
                row_y,
                cell_w,
                theme,
            );
        }

        // Syntax-highlighted text rows. Use pre-shaped lines from the cache
        // when available (avoids re-shaping unchanged lines), falling back to
        // inline shaping otherwise.
        for i in 0..visible_rows {
            if i >= visible_lines.len() {
                break;
            }
            let (_row, line_text, spans) = &visible_lines[i];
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
                window,
                cx,
                line_text,
                spans,
                code_x,
                row_y,
                cell_w,
                cell_h,
                font,
                scroll_left,
                theme,
            );
        }

        // Cursor.
        let cursor_x = code_x + cursor_pos.col as f32 * cell_w;
        let cursor_y = origin_y + TOP_PAD + (cursor_pos.line as f32 - scroll_top as f32) * cell_h;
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
            visible_lines,
            cursor_pos,
            theme,
            font,
        );
    }
}
