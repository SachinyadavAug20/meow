use gpui::px;
use gpui::{Bounds, ShapedLine, Window, point, size};

use meow_core::Position;
use meow_core::utf8::clamp_char_boundary;
use meow_engine::workspace_search::{find_from, smart_case};

use crate::canvas::canvas_painting::paint_quad;
use crate::canvas::canvas_row::CanvasRow;
use crate::theme::Theme;

/// Paint search-match highlights for every visible occurrence of `pattern` on
/// each visual (wrapped) row. The occurrence under the cursor is painted with
/// the accent color; all others use `theme.search_match`.
///
/// Match columns are converted to exact pixel coordinates via
/// `ShapedLine::x_for_index` (not `col * cell_w`), so highlights align
/// pixel-for-pixel on both column 0 and indented lines.
#[allow(clippy::too_many_arguments)]
pub fn paint_search_highlights(
    window: &mut Window,
    visible_lines: &[CanvasRow],
    shaped_lines: &[ShapedLine],
    cursor_pos: Position,
    search_pattern: &str,
    code_x: f32,
    cell_w: f32,
    cell_h: f32,
    origin_y: f32,
    _scroll_top: usize,
    h: f32,
    theme: &Theme,
) {
    const TOP_PAD: f32 = 8.0;
    let case_sensitive = smart_case(search_pattern);
    let pat_len = search_pattern.chars().count();
    for (i, row) in visible_lines.iter().enumerate() {
        let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
        if row_y < origin_y || row_y >= origin_y + h {
            continue;
        }
        let mut start = 0;
        while let Some(col) = find_from(&row.text, search_pattern, start, case_sensitive) {
            let end = col + pat_len;
            let is_current = row.logical_line == cursor_pos.line
                && cursor_pos.col >= row.start_char + col
                && cursor_pos.col < row.start_char + end;
            let color = if is_current {
                theme.search_current
            } else {
                theme.search_match
            };
            // Convert character columns (relative to `row.text`) to UTF-8 byte
            // offsets into the shaped line, then to exact pixel x via
            // `ShapedLine::x_for_index`. Falls back to `col * cell_w` when no
            // shaped line is available.
            let shaped = shaped_lines.get(i);
            let text = shaped.map(|s| s.text.as_str()).unwrap_or(row.text.as_str());
            let start_byte = clamp_char_boundary(text, col);
            let end_byte = clamp_char_boundary(text, end);
            let x_start = code_x
                + shaped
                    .map(|s| s.x_for_index(start_byte).to_f64() as f32)
                    .unwrap_or(start_byte as f32 * cell_w);
            let x_end = code_x
                + shaped
                    .map(|s| s.x_for_index(end_byte).to_f64() as f32)
                    .unwrap_or(end_byte as f32 * cell_w);
            paint_quad(
                window,
                Bounds::new(
                    point(px(x_start), px(row_y)),
                    size(px((x_end - x_start).max(cell_w)), px(cell_h)),
                ),
                color,
            );
            start = end;
        }
    }
}
