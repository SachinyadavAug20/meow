//! Gutter painting: line numbers and active-line highlight.

use gpui::{App, Bounds, Window, point, px};

use meow_core::Position;

use crate::canvas_painting::{GUTTER_FONT_SIZE, LINE_NUMBER_WIDTH, paint_quad, paint_quad_rgba};
use crate::canvas_row::CanvasRow;
use crate::canvas_text::{make_run, sanitize_for_shape};
use crate::theme::Theme;

/// Paint one line number in the gutter, right-aligned.
///
/// Supports three modes:
/// - Absolute only (`show_line_numbers`, `!show_relative`): every first
///   segment shows its 1-based line number; the cursor line is highlighted.
/// - Relative only (`!show_line_numbers`, `show_relative`): every first
///   segment shows the distance to the cursor line; the cursor line shows "0".
/// - Hybrid (both on, the default): the cursor line shows its absolute number
///   highlighted; all other lines show their relative distance.
///
/// `gutter_width` is the total gutter width in px, used for right-alignment.
/// It auto-scales to `max(4, digits(line_count) + 1) * cell_w` so line numbers
/// never clip on large files.
#[allow(clippy::too_many_arguments)]
pub fn paint_line_number(
    window: &mut Window,
    cx: &mut App,
    number: usize,
    show_relative: bool,
    show_line_numbers: bool,
    cursor_line: usize,
    active: bool,
    origin_x: f32,
    y: f32,
    gutter_width: f32,
    cell_w: f32,
    theme: &Theme,
) {
    // Hybrid / relative / absolute display logic (Neovim `number` +
    // `relativenumber`).
    let (display, color) = if show_line_numbers && show_relative {
        // Hybrid mode: absolute on the cursor line, relative elsewhere.
        if active {
            (format!("{number}"), theme.gutter_active)
        } else {
            (format!("{}", number.abs_diff(cursor_line)), theme.gutter_fg)
        }
    } else if show_relative && !show_line_numbers {
        // Relative-only mode: "0" on the cursor line, distance elsewhere.
        if active {
            ("0".to_string(), theme.gutter_active)
        } else {
            (format!("{}", number.abs_diff(cursor_line)), theme.gutter_fg)
        }
    } else if show_line_numbers {
        // Absolute-only mode.
        if active {
            (format!("{number}"), theme.gutter_active)
        } else {
            (format!("{number}"), theme.gutter_fg)
        }
    } else {
        // Line numbers disabled: nothing to paint.
        return;
    };
    let text = display;
    // Line numbers always render in regular weight (never bold) so they recede
    // behind the code; active vs inactive is distinguished by color alone.
    let weight = gpui::FontWeight::NORMAL;
    // Strictly right-aligned inside the gutter with a 4px inner margin so the
    // digits never touch the gutter's right edge.
    let x = origin_x + gutter_width - 4.0 - (text.chars().count() as f32) * cell_w;
    let font = gpui::font(theme.code_font.clone());
    let runs = vec![make_run(
        &text,
        &font,
        color,
        false,
        weight == gpui::FontWeight::BOLD,
    )];
    if let Some((shaped_text, runs)) = sanitize_for_shape(&text, &runs, color) {
        let shaped =
            window
                .text_system()
                .shape_line(shaped_text, gpui::px(GUTTER_FONT_SIZE), &runs, None);
        let _ = shaped.paint(
            gpui::point(px(x), px(y)),
            gpui::px(GUTTER_FONT_SIZE),
            window,
            cx,
        );
    }
}

/// Paint the active-line highlight: a whisper-quiet background tint across the
/// full editor width plus a 2px accent bar on the gutter's left edge.
/// Painted even on blank lines so the cursor line is always visible.
#[allow(clippy::too_many_arguments)]
pub fn paint_active_line_highlight(
    window: &mut Window,
    cursor_row_idx: Option<usize>,
    visible_lines: &[CanvasRow],
    cursor_pos: Position,
    origin_y: f32,
    cell_h: f32,
    h: f32,
    code_x: f32,
    gutter_x: f32,
    gutter_w: f32,
    w: f32,
    left_pad: f32,
    theme: &Theme,
) {
    let Some(idx) = cursor_row_idx else {
        return;
    };
    let row = &visible_lines[idx];
    if row.logical_line != cursor_pos.line {
        return;
    }
    let active_y = origin_y + cell_h * idx as f32;
    if active_y < origin_y || active_y >= origin_y + h {
        return;
    }
    // Subtle background tint across the entire code area.
    paint_quad_rgba(
        window,
        Bounds::new(
            point(px(code_x), px(active_y)),
            gpui::size(px(w - gutter_w - left_pad), px(cell_h)),
        ),
        gpui::Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.035,
        },
    );
    // 2px vertical accent bar on the gutter's left edge.
    paint_quad(
        window,
        Bounds::new(
            point(px(gutter_x), px(active_y)),
            gpui::size(px(2.0), px(cell_h)),
        ),
        theme.accent,
    );
}

/// Paint gutter line numbers for all visible first-segment rows.
/// Skips wrapped continuation rows (Neovim behavior — blank gutter there).
#[allow(clippy::too_many_arguments)]
pub fn paint_gutter_line_numbers(
    window: &mut Window,
    cx: &mut App,
    visible_lines: &[CanvasRow],
    cursor_pos: Position,
    show_relative: bool,
    show_line_numbers: bool,
    origin_y: f32,
    cell_h: f32,
    h: f32,
    gutter_x: f32,
    gutter_w: f32,
    cell_w: f32,
    theme: &Theme,
) {
    let visible_rows = ((h / cell_h).max(1.0)) as usize;
    for (i, row) in visible_lines.iter().enumerate().take(visible_rows) {
        if !row.is_first_segment {
            continue;
        }
        let row_y = origin_y + cell_h * i as f32;
        let is_current_line = row.logical_line == cursor_pos.line;
        paint_line_number(
            window,
            cx,
            row.logical_line + 1,
            show_relative,
            show_line_numbers,
            cursor_pos.line + 1,
            is_current_line,
            gutter_x,
            row_y,
            gutter_w,
            cell_w,
            theme,
        );
    }
}

/// Gutter width in px (fixed default for when dynamic sizing is not available).
pub const GUTTER_WIDTH_DEFAULT: f32 = LINE_NUMBER_WIDTH;
