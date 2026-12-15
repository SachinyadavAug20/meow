use gpui::px;
use gpui::{Bounds, Window, point, size};

use meow_core::Position;
use meow_engine::workspace_search::{find_from, smart_case};

use crate::canvas_painting::paint_quad;
use crate::canvas_row::CanvasRow;
use crate::theme::Theme;

/// Paint search-match highlights for every visible occurrence of `pattern` on
/// each visual (wrapped) row. The occurrence under the cursor is painted with
/// the accent color; all others use `theme.search_match`.
#[allow(clippy::too_many_arguments)]
pub fn paint_search_highlights(
    window: &mut Window,
    visible_lines: &[CanvasRow],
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
            let abs_col = row.start_char + col;
            let is_current = row.logical_line == cursor_pos.line
                && cursor_pos.col >= abs_col
                && cursor_pos.col < abs_col + pat_len;
            let color = if is_current {
                theme.search_current
            } else {
                theme.search_match
            };
            paint_quad(
                window,
                Bounds::new(
                    point(px(code_x + abs_col as f32 * cell_w), px(row_y)),
                    size(px((end - col) as f32 * cell_w), px(cell_h)),
                ),
                color,
            );
            start = end;
        }
    }
}
