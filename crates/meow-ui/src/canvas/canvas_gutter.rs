//! Gutter painting: line numbers and active-line highlight.

use gpui::{App, Bounds, Window, point, px};

use std::collections::HashMap;
use std::path::Path;

use meow_core::Position;
use meow_engine::git_gutter::GitLineChange;

use crate::canvas::canvas_painting::{FONT_SIZE, GUTTER_FONT_SIZE, LINE_NUMBER_WIDTH, paint_quad};
use crate::canvas::canvas_row::CanvasRow;
use crate::canvas::canvas_text::{make_run, sanitize_for_shape};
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
    cell_h: f32,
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

    // --- Baseline alignment: pin gutter digits to the same typographic
    // baseline as the code text (painted with `cell_h` line height) so there
    // is zero vertical drift between gutter numbers and code.
    let text_system = window.text_system();
    let code_font = gpui::font(theme.code_font.clone());
    let code_font_id = text_system.resolve_font(&code_font);
    let code_font_size = gpui::px(FONT_SIZE);
    let code_ascent = text_system.ascent(code_font_id, code_font_size).to_f64() as f32;
    let code_descent = text_system
        .descent(code_font_id, code_font_size)
        .to_f64()
        .abs() as f32;

    let gutter_font = gpui::font(theme.ui_font.clone());
    let gutter_font_id = text_system.resolve_font(&gutter_font);
    let gutter_font_size = gpui::px(GUTTER_FONT_SIZE);
    let gutter_ascent = text_system
        .ascent(gutter_font_id, gutter_font_size)
        .to_f64() as f32;

    let code_top = (cell_h - (code_ascent + code_descent)) * 0.5;
    let gutter_y = y + code_top + (code_ascent - gutter_ascent);

    let font = gpui::font(theme.ui_font.clone());
    let runs = vec![make_run(
        &text,
        &font,
        color,
        false,
        weight == gpui::FontWeight::BOLD,
    )];
    if let Some((shaped_text, runs)) = sanitize_for_shape(&text, &runs, color, &font) {
        let shaped =
            window
                .text_system()
                .shape_line(shaped_text, gpui::px(GUTTER_FONT_SIZE), &runs, None);
        let _ = shaped.paint(
            gpui::point(px(x), px(gutter_y)),
            gpui::px(GUTTER_FONT_SIZE),
            window,
            cx,
        );
    }
}

/// Paint the active-line highlight: a whisper-quiet background tint across the
/// full editor width (starting right after the 2px Mint gutter bar) plus the
/// 2px accent bar on the gutter's left edge. Painted even on blank lines so
/// the cursor line is always visible. The gutter bar, line number, and code
/// text form ONE continuous horizontal band with zero un-tinted gap.
#[allow(clippy::too_many_arguments)]
pub fn paint_active_line_highlight(
    window: &mut Window,
    cursor_row_idx: Option<usize>,
    visible_lines: &[CanvasRow],
    cursor_pos: Position,
    origin_y: f32,
    cell_h: f32,
    h: f32,
    _code_x: f32,
    gutter_x: f32,
    _gutter_w: f32,
    _w: f32,
    _left_pad: f32,
    theme: &Theme,
) {
    let Some(idx) = cursor_row_idx else {
        return;
    };
    let row = &visible_lines[idx];
    if row.logical_line != cursor_pos.line {
        return;
    }
    // Apply TOP_PAD so the band aligns with code text rows.
    let active_y = origin_y + crate::canvas::canvas_painting::TOP_PAD + cell_h * idx as f32;
    if active_y < origin_y || active_y >= origin_y + h {
        return;
    }
    // Subtle background tint across the ENTIRE row width starting immediately
    // after the 2px Mint gutter bar (x = gutter_x + 2.0), extending to the
    // right canvas edge. This eliminates the un-tinted gap between the Mint
    // indicator and the code text, and covers the gutter line-number area so
    // the bar, number, and code form one continuous band.
    paint_quad(
        window,
        Bounds::new(
            point(px(gutter_x + 2.0), px(active_y)),
            gpui::size(px(_w - 2.0), px(cell_h)),
        ),
        theme.bg_cursor_line,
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
        // Apply TOP_PAD so gutter numbers sit on the same baseline as code
        // text (which starts at origin_y + TOP_PAD + cell_h * i).
        let row_y = origin_y + crate::canvas::canvas_painting::TOP_PAD + cell_h * i as f32;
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
            cell_h,
            theme,
        );
    }
}

/// Paint live git diff gutter indicators on the right edge of the gutter.
///
/// For each visible first-segment row whose logical line is present in
/// `git_changes` for `path`:
/// - `Added` / `Modified`: a crisp 2px-wide vertical indicator strip on the
///   right edge of the gutter (`success` / `accent`).
/// - `DeletedBelow`: a 2px-high horizontal tick in `error` at the bottom edge
///   of the row.
///
/// Indicators use `rounded_none()` and sit flush against the gutter's right
/// edge so they never overlap the code text.
#[allow(clippy::too_many_arguments)]
pub fn paint_git_gutter_indicators(
    window: &mut Window,
    visible_lines: &[CanvasRow],
    git_changes: &HashMap<std::path::PathBuf, HashMap<usize, GitLineChange>>,
    path: &Path,
    origin_y: f32,
    cell_h: f32,
    h: f32,
    gutter_x: f32,
    gutter_w: f32,
    theme: &Theme,
) {
    let visible_rows = ((h / cell_h).max(1.0)) as usize;
    let indicator_x = gutter_x + gutter_w - 2.0;
    for (i, row) in visible_lines.iter().enumerate().take(visible_rows) {
        if !row.is_first_segment {
            continue;
        }
        let Some(change) = git_changes
            .get(path)
            .and_then(|lines| lines.get(&row.logical_line))
        else {
            continue;
        };
        let row_y = origin_y + crate::canvas::canvas_painting::TOP_PAD + cell_h * i as f32;
        match change {
            GitLineChange::Added | GitLineChange::Modified => {
                let color = match change {
                    GitLineChange::Added => theme.success,
                    GitLineChange::Modified => theme.accent,
                    _ => unreachable!(),
                };
                paint_quad(
                    window,
                    Bounds::new(
                        point(px(indicator_x), px(row_y)),
                        gpui::size(px(2.0), px(cell_h)),
                    ),
                    color,
                );
            }
            GitLineChange::DeletedBelow => {
                // 2px high horizontal tick at the bottom edge of the row.
                let tick_y = row_y + cell_h - 2.0;
                paint_quad(
                    window,
                    Bounds::new(
                        point(px(indicator_x), px(tick_y)),
                        gpui::size(px(2.0), px(2.0)),
                    ),
                    theme.error,
                );
            }
        }
    }
}

/// Gutter width in px (fixed default for when dynamic sizing is not available).
pub const GUTTER_WIDTH_DEFAULT: f32 = LINE_NUMBER_WIDTH;
