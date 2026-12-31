//! Selection highlight painting for the editor canvas.

use gpui::{Bounds, Window, px};

use meow_core::{Mode, Selection};

use crate::canvas::canvas_cursor::row_x_for_col;
use crate::canvas::canvas_painting::{TOP_PAD, paint_quad};
use crate::canvas::canvas_row::CanvasRow;
use crate::theme::Theme;

/// Paint the selection highlight across wrapped visual rows.
///
/// In `VisualLine` mode the highlight spans the full visible row width
/// (Neovim behavior); charwise `Visual` stays tight to glyph bounds.
#[allow(clippy::too_many_arguments, reason = "geometric paint helper")]
pub fn paint_selection(
    window: &mut Window,
    visible_lines: &[CanvasRow],
    shaped_lines: &[gpui::ShapedLine],
    origin_x: f32,
    origin_y: f32,
    cell_w: f32,
    cell_h: f32,
    w: f32,
    h: f32,
    code_x: f32,
    vim_mode: Mode,
    selection: Selection,
    theme: &Theme,
) {
    if selection.is_empty() {
        return;
    }
    let sel_start = selection.start();
    let sel_end = selection.end();
    // `VisualLine` selects the whole logical line (including its newline); in
    // `Visual` a line's newline counts as selected once the line lies strictly
    // before the end line, or for empty lines anywhere in the selected range
    // (Neovim/Zed style).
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
        // In VisualLine mode the highlight spans the full visible row width
        // (code_x to canvas right edge), including blank lines inside the
        // selection — Neovim behavior. Charwise Visual stays tight to glyph
        // bounds.
        let x_start = if is_visual_line {
            code_x
        } else {
            let (x, _) = row_x_for_col(code_x, row, shaped_lines.get(i), overlap_start, cell_w);
            x
        };
        let x_end = if is_visual_line {
            origin_x + w
        } else if newline_inside {
            // Paint through the newline cell so empty / full lines are
            // unmistakably highlighted.
            let (_x, glyph_w) = row_x_for_col(
                code_x,
                row,
                shaped_lines.get(i),
                row.end_char.saturating_add(1),
                cell_w,
            );
            _x + glyph_w
        } else {
            let (x, _) = row_x_for_col(code_x, row, shaped_lines.get(i), overlap_end, cell_w);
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
