//! Word-under-cursor occurrence highlighting for the editor canvas.
//!
//! Paints a subtle 0px-tinted quad behind each visible occurrence of the word
//! under the cursor. All rendering is sharp on the 0px grid
//! (`.rounded_none()` is implicit for paint quads). Kept in a separate file so
//! `canvas_editor.rs` stays under the 300 LOC cap.

use gpui::px;
use gpui::{Bounds, ShapedLine, Window, point, size};

use crate::canvas::canvas_painting::paint_quad_rgba;
use crate::canvas::canvas_row::CanvasRow;
use crate::theme::Theme;
use meow_core::{Selection, utf8::clamp_char_boundary};

/// Paint a soft tint behind every visible occurrence of the cursor's word.
///
/// `occurrences` holds `(logical_line, start_char, end_char)` in absolute char
/// columns of each logical line, as produced by
/// [`meow_core::word_occurrences::find_visible_occurrences`]. Each occurrence
/// is intersected with the visual row's segment `[row.start_char,
/// row.end_char)` so wrapped lines highlight only their on-screen portion.
///
/// Match coordinates are converted to exact pixel x via
/// `ShapedLine::x_for_index` (falling back to `col * cell_w`), so highlights
/// align pixel-for-pixel like the search highlights in `canvas_search.rs`.
#[allow(clippy::too_many_arguments)]
pub fn paint_word_occurrences(
    window: &mut Window,
    visible_lines: &[CanvasRow],
    shaped_lines: &[ShapedLine],
    occurrences: &[(usize, usize, usize)],
    code_x: f32,
    cell_w: f32,
    cell_h: f32,
    origin_y: f32,
    h: f32,
    theme: &Theme,
) {
    const TOP_PAD: f32 = 8.0;
    // Subtle low-alpha tint of the brand accent (~14%).
    let tint = theme.accent_soft();
    for (i, row) in visible_lines.iter().enumerate() {
        let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
        if row_y < origin_y || row_y >= origin_y + h {
            continue;
        }
        for &(occ_line, occ_start, occ_end) in occurrences {
            if occ_line != row.logical_line {
                continue;
            }
            // Intersect the absolute occurrence range with this row's segment.
            let s = occ_start.max(row.start_char);
            let e = occ_end.min(row.end_char);
            if s >= e {
                continue;
            }
            let local_s = s - row.start_char;
            let local_e = e - row.start_char;
            let shaped = shaped_lines.get(i);
            let text = shaped.map(|s| s.text.as_str()).unwrap_or(row.text.as_str());
            let start_byte = clamp_char_boundary(text, local_s);
            let end_byte = clamp_char_boundary(text, local_e);
            let x_start = code_x
                + shaped
                    .map(|s| s.x_for_index(start_byte).to_f64() as f32)
                    .unwrap_or(local_s as f32 * cell_w);
            let x_end = code_x
                + shaped
                    .map(|s| s.x_for_index(end_byte).to_f64() as f32)
                    .unwrap_or(local_e as f32 * cell_w);
            let width = (x_end - x_start).max(cell_w);
            paint_quad_rgba(
                window,
                Bounds::new(point(px(x_start), px(row_y)), size(px(width), px(cell_h))),
                tint,
            );
        }
    }
}

/// Paint word-under-cursor occurrence highlights only when no search pattern
/// is active, no selection is present, and there are occurrences to paint.
/// This keeps the call site in `canvas_editor.rs` to a single line.
#[allow(clippy::too_many_arguments)]
pub fn paint_word_occurrences_if_applicable(
    window: &mut Window,
    visible_lines: &[CanvasRow],
    shaped_lines: &[ShapedLine],
    occurrences: &[(usize, usize, usize)],
    code_x: f32,
    cell_w: f32,
    cell_h: f32,
    origin_y: f32,
    h: f32,
    theme: &Theme,
    search_pattern: Option<&str>,
    selection: Selection,
) {
    if search_pattern.is_some() || !selection.is_empty() || occurrences.is_empty() {
        return;
    }
    paint_word_occurrences(
        window,
        visible_lines,
        shaped_lines,
        occurrences,
        code_x,
        cell_w,
        cell_h,
        origin_y,
        h,
        theme,
    );
}
