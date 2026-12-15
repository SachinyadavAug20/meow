use gpui::px;
use gpui::{Bounds, Window, point, size};

use crate::canvas_painting::{LINE_NUMBER_WIDTH, paint_quad};
use crate::theme::Theme;

/// Paint subtle indent-guide lines at every 4-column indentation stop inside
/// leading whitespace of an indented line. Skipped for column 0.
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
) {
    // Measure leading whitespace width in columns.
    let leading_ws = line_text.chars().take_while(|c| c.is_whitespace()).count();
    if leading_ws == 0 {
        return;
    }
    // The x position of column 0 code (after gutter + left pad, minus scroll).
    let code_x0 = origin_x + LINE_NUMBER_WIDTH + crate::canvas_painting::LEFT_PAD
        - scroll_left as f32 * cell_w;
    // Paint a 1px guide at every 4-column stop within the leading whitespace.
    let mut col = 4usize;
    while col <= leading_ws {
        let x = code_x0 + col as f32 * cell_w;
        paint_quad(
            window,
            Bounds::new(point(px(x), px(y)), size(px(1.0), px(cell_h))),
            theme.indent_guide,
        );
        col += 4;
    }
}
