use gpui::px;
use gpui::{Bounds, Window, point, size};

use crate::canvas::canvas_painting::{LINE_NUMBER_WIDTH, paint_quad};
use crate::theme::Theme;

/// Columns per indent stop (matches the 4-column guide spacing below).
const TAB_WIDTH: usize = 4;

/// Paint subtle indent-guide lines at every 4-column indentation stop inside
/// leading whitespace of an indented line. Skipped for column 0.
///
/// When `current_line_idx` matches `cursor_line_idx`, the guide column
/// matching the cursor line's enclosing indent level is painted in
/// `theme.border_active` (active scope) while all other guides stay
/// `theme.border_subtle`.
#[allow(clippy::too_many_arguments)]
pub fn paint_indent_guides(
    window: &mut Window,
    line_text: &str,
    origin_x: f32,
    y: f32,
    cell_h: f32,
    cell_w: f32,
    scroll_left: usize,
    theme: &Theme,
    cursor_line_idx: Option<usize>,
    current_line_idx: usize,
) {
    // Measure leading whitespace width in columns.
    let leading_ws = line_text.chars().take_while(|c| c.is_whitespace()).count();
    if leading_ws == 0 {
        return;
    }

    // Determine the active guide column from the cursor line's indent level.
    let active_guide_col = if cursor_line_idx == Some(current_line_idx) {
        Some(leading_ws / TAB_WIDTH * TAB_WIDTH)
    } else {
        None
    };

    // The x position of column 0 code (after gutter + left pad, minus scroll).
    let code_x0 = origin_x + LINE_NUMBER_WIDTH + crate::canvas::canvas_painting::LEFT_PAD
        - scroll_left as f32 * cell_w;
    // Paint a 1px guide at every 4-column stop within the leading whitespace.
    let mut col = 4usize;
    while col <= leading_ws {
        let x = code_x0 + col as f32 * cell_w;
        let color = if active_guide_col == Some(col) {
            theme.border_active
        } else {
            theme.indent_guide
        };
        paint_quad(
            window,
            Bounds::new(point(px(x), px(y)), size(px(1.0), px(cell_h))),
            color,
        );
        col += 4;
    }
}
