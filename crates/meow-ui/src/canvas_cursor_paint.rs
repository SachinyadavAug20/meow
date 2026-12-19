//! Text cursor painting — extracted from `canvas_painting.rs` to keep files
//! under the 300 LOC cap.

use gpui::{App, Bounds, Window, point, px, size};

use meow_core::{Mode, Position};

use crate::canvas_painting::{FONT_SIZE, paint_quad};
use crate::canvas_row::CanvasRow;
use crate::canvas_text::{make_run, sanitize_for_shape};
use crate::theme::Theme;

/// Paint the text cursor for the given Vim mode.
///
/// `cursor_row` is the `CanvasRow` (visual segment) containing the cursor, so
/// the cursor can paint the character under it even when the line is wrapped.
/// `cursor_w` is the exact shaped glyph width (from `ShapedLine::x_for_index`),
/// never a `cell_w` estimate — this prevents the block cursor from cutting
/// characters in half.
#[allow(clippy::too_many_arguments)]
pub fn paint_cursor(
    window: &mut Window,
    cx: &mut App,
    cursor_x: f32,
    cursor_y: f32,
    cursor_w: f32,
    cell_h: f32,
    vim_mode: Mode,
    cursor_visible: bool,
    line_count: usize,
    cursor_row: Option<&CanvasRow>,
    cursor_pos: Position,
    theme: &Theme,
    font: &gpui::Font,
) {
    if !cursor_visible {
        return;
    }
    let cursor_color = theme.cursor;
    match vim_mode {
        Mode::Normal | Mode::Visual | Mode::VisualLine => {
            // On an empty line (or at EOL) paint a full cell_w x cell_h Mint
            // block at col 0 representing the newline character (Neovim/Zed
            // style), so the cursor never vanishes on blank lines.
            let at_eol = cursor_row
                .map(|r| cursor_pos.col >= r.end_char)
                .unwrap_or(false);
            let is_empty_line = cursor_row.map(|r| r.text.is_empty()).unwrap_or(false);
            if is_empty_line || at_eol {
                // Paint the full block on the newline cell. On a blank line
                // col is 0; at EOL col may be > 0 but row_x_for_col already
                // returned the exact pixel right edge of the line.
                paint_quad(
                    window,
                    Bounds::new(
                        point(px(cursor_x), px(cursor_y)),
                        size(px(cursor_w), px(cell_h)),
                    ),
                    cursor_color,
                );
                // Repaint the character under the block in theme.cursor_text
                // so it reads crystal-clear on the cursor background (Neovim
                // / Zed style).
                if let Some(row) = cursor_row
                    && let Some(ch) = row
                        .text
                        .chars()
                        .nth(cursor_pos.col.saturating_sub(row.start_char))
                {
                    let runs = vec![make_run(
                        &ch.to_string(),
                        font,
                        theme.cursor_text,
                        false,
                        false,
                    )];
                    if let Some((text, runs)) =
                        sanitize_for_shape(&ch.to_string(), &runs, theme.background)
                    {
                        let shaped =
                            window
                                .text_system()
                                .shape_line(text, gpui::px(FONT_SIZE), &runs, None);
                        let _ = shaped.paint(
                            point(px(cursor_x), px(cursor_y)),
                            gpui::px(cell_h),
                            window,
                            cx,
                        );
                    }
                }
                return;
            }

            paint_quad(
                window,
                Bounds::new(
                    point(px(cursor_x), px(cursor_y)),
                    size(px(cursor_w), px(cell_h)),
                ),
                cursor_color,
            );
            if cursor_pos.line < line_count
                && let Some(row) = cursor_row
                && let Some(ch) = row
                    .text
                    .chars()
                    .nth(cursor_pos.col.saturating_sub(row.start_char))
                && ch != ' '
            {
                let runs = vec![make_run(
                    &ch.to_string(),
                    font,
                    theme.cursor_text,
                    false,
                    false,
                )];
                if let Some((text, runs)) =
                    sanitize_for_shape(&ch.to_string(), &runs, theme.background)
                {
                    let shaped =
                        window
                            .text_system()
                            .shape_line(text, gpui::px(FONT_SIZE), &runs, None);
                    let _ = shaped.paint(
                        point(px(cursor_x), px(cursor_y)),
                        gpui::px(cell_h),
                        window,
                        cx,
                    );
                }
            }
        }
        Mode::Insert | Mode::Replace => {
            // Always paint a crisp 2px x cell_h Mint vertical beam at cursor_x
            // (even on blank lines and at EOL after the last typed character).
            // cursor_visible defaults to true whenever typing/moving so the
            // beam never blinks away mid-typing.
            let width = if matches!(vim_mode, Mode::Replace) {
                cursor_w
            } else {
                2.0
            };
            let height = if matches!(vim_mode, Mode::Replace) {
                2.0
            } else {
                cell_h
            };
            let y_offset = if matches!(vim_mode, Mode::Replace) {
                cursor_y + cell_h - 2.0
            } else {
                cursor_y
            };
            paint_quad(
                window,
                Bounds::new(
                    point(px(cursor_x), px(y_offset)),
                    size(px(width), px(height)),
                ),
                cursor_color,
            );
        }
        _ => {}
    }
}
