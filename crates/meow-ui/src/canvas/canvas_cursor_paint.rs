//! Text cursor painting — extracted from `canvas_painting.rs` to keep files
//! under the 300 LOC cap.

use gpui::{App, Bounds, Window, point, px, size};

use meow_core::{Mode, Position};

use crate::canvas::canvas_painting::{FONT_SIZE, paint_quad};
use crate::canvas::canvas_row::CanvasRow;
use crate::canvas::canvas_text::{make_run, sanitize_for_shape};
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
    font_size: f32,
    vim_mode: Mode,
    cursor_visible: bool,
    line_count: usize,
    cursor_row: Option<&CanvasRow>,
    cursor_pos: Position,
    theme: &Theme,
    font: &gpui::Font,
    // `true` when the code editor owns keyboard focus. When `false`, the
    // cursor is painted as a dimmed hollow outline so the user knows
    // keystrokes won't go to the editor.
    editor_active: bool,
) {
    if !cursor_visible {
        return;
    }
    let cursor_color = theme.cursor;
    let dim_color = theme.fg_muted;
    let active_color = if editor_active {
        cursor_color
    } else {
        dim_color
    };
    match vim_mode {
        Mode::Normal | Mode::Visual | Mode::VisualLine => {
            // On an empty line (or at EOL) paint a full cell_w block at col 0
            // representing the newline character (Neovim/Zed style), so the
            // cursor never vanishes on blank lines. Inset vertically by 1.5px
            // top & bottom so it feels crisp rather than a harsh full-height
            // wall, and render the character underneath in high-contrast
            // inverted ink.
            let at_eol = cursor_row
                .map(|r| cursor_pos.col >= r.end_char)
                .unwrap_or(false);
            let is_empty_line = cursor_row.map(|r| r.text.is_empty()).unwrap_or(false);
            if is_empty_line || at_eol {
                let inset_y = cursor_y + 1.5;
                let inset_h = (cell_h - 3.0).max(font_size);
                if editor_active {
                    paint_quad(
                        window,
                        Bounds::new(
                            point(px(cursor_x), px(inset_y)),
                            size(px(cursor_w), px(inset_h)),
                        ),
                        active_color,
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
                            sanitize_for_shape(&ch.to_string(), &runs, theme.background, font)
                        {
                            let shaped = window.text_system().shape_line(
                                text,
                                gpui::px(FONT_SIZE),
                                &runs,
                                None,
                            );
                            let _ = shaped.paint(
                                point(px(cursor_x), px(inset_y)),
                                gpui::px(inset_h),
                                window,
                                cx,
                            );
                        }
                    }
                } else {
                    // Hollow 1px outline block when the editor does NOT have focus.
                    let border = 1.0;
                    paint_quad(
                        window,
                        Bounds::new(
                            point(px(cursor_x), px(inset_y)),
                            size(px(cursor_w), px(border)),
                        ),
                        active_color,
                    ); // top
                    paint_quad(
                        window,
                        Bounds::new(
                            point(px(cursor_x), px(inset_y + inset_h - border)),
                            size(px(cursor_w), px(border)),
                        ),
                        active_color,
                    ); // bottom
                    paint_quad(
                        window,
                        Bounds::new(
                            point(px(cursor_x), px(inset_y)),
                            size(px(border), px(inset_h)),
                        ),
                        active_color,
                    ); // left
                    paint_quad(
                        window,
                        Bounds::new(
                            point(px(cursor_x + cursor_w - border), px(inset_y)),
                            size(px(border), px(inset_h)),
                        ),
                        active_color,
                    ); // right
                }
                return;
            }

            let inset_y = cursor_y + 1.5;
            let inset_h = (cell_h - 3.0).max(font_size);
            if editor_active {
                paint_quad(
                    window,
                    Bounds::new(
                        point(px(cursor_x), px(inset_y)),
                        size(px(cursor_w), px(inset_h)),
                    ),
                    active_color,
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
                        sanitize_for_shape(&ch.to_string(), &runs, theme.background, font)
                    {
                        let shaped =
                            window
                                .text_system()
                                .shape_line(text, gpui::px(FONT_SIZE), &runs, None);
                        let _ = shaped.paint(
                            point(px(cursor_x), px(inset_y)),
                            gpui::px(inset_h),
                            window,
                            cx,
                        );
                    }
                }
            } else {
                // Hollow 1px outline block when the editor does NOT have focus.
                paint_hollow_outline(window, cursor_x, cursor_y, cursor_w, inset_h, active_color);
            }
        }
        Mode::Insert | Mode::Replace => {
            // Always paint a crisp vertical `|` beam at cursor_x, inset
            // vertically inside the row (top = row_y + 3.0, height =
            // cell_h - 6.0) so it matches the optical cap-to-descender height
            // of the text instead of slamming into the active-line band's
            // top/bottom borders. Width: 2.0px for Insert (crisp on 1x
            // displays), full glyph width for Replace.
            let width = if matches!(vim_mode, Mode::Replace) {
                cursor_w
            } else {
                2.0
            };
            let y_offset = cursor_y + 3.0;
            let height = (cell_h - 6.0).max(font_size);
            if editor_active {
                paint_quad(
                    window,
                    Bounds::new(
                        point(px(cursor_x), px(y_offset)),
                        size(px(width), px(height)),
                    ),
                    active_color,
                );
            } else {
                // Thin dimmed 1px beam when the editor does NOT have focus.
                paint_quad(
                    window,
                    Bounds::new(point(px(cursor_x), px(y_offset)), size(px(1.0), px(height))),
                    active_color,
                );
            }
        }
        _ => {}
    }
}

/// Paint the editor text cursor: locate the cursor row, compute its position,
/// and delegate to [`paint_cursor`] which handles solid vs hollow rendering
/// based on `editor_active`.
#[allow(clippy::too_many_arguments)]
/// Paint a hollow 1px outline block (no fill) at the given position/size.
/// Used for the editor cursor when the editor does not own keyboard focus.
fn paint_hollow_outline(window: &mut Window, x: f32, y: f32, w: f32, h: f32, color: u32) {
    let border = 1.0;
    paint_quad(
        window,
        Bounds::new(point(px(x), px(y)), size(px(w), px(border))),
        color,
    ); // top
    paint_quad(
        window,
        Bounds::new(point(px(x), px(y + h - border)), size(px(w), px(border))),
        color,
    ); // bottom
    paint_quad(
        window,
        Bounds::new(point(px(x), px(y)), size(px(border), px(h))),
        color,
    ); // left
    paint_quad(
        window,
        Bounds::new(point(px(x + w - border), px(y)), size(px(border), px(h))),
        color,
    ); // right
}
