use gpui::px;
use gpui::{Bounds, ShapedLine, Window, point, size};

use meow_core::{Mode, Position};

use crate::canvas::canvas_cursor::row_x_for_col;
use crate::canvas::canvas_painting::{TOP_PAD, paint_quad};
use crate::canvas::canvas_row::CanvasRow;
use crate::theme::Theme;

/// Paint matching bracket highlight boxes on both brackets when the cursor sits
/// on `()[]{}<>`. Uses `theme.match_bracket` for the bottom border and a subtle
/// background.
///
/// Works across wrapped visual rows: both brackets are located on the full
/// logical line (reassembled from its segments) and painted on whatever visual
/// row each falls on.
#[allow(clippy::too_many_arguments)]
pub fn paint_matching_brackets(
    window: &mut Window,
    cursor_pos: Position,
    vim_mode: Mode,
    visible_lines: &[CanvasRow],
    shaped_lines: &[ShapedLine],
    code_x: f32,
    cell_w: f32,
    cell_h: f32,
    origin_y: f32,
    _scroll_top: usize,
    h: f32,
    theme: &Theme,
) {
    if !matches!(
        vim_mode,
        Mode::Normal | Mode::Insert | Mode::Visual | Mode::VisualLine
    ) {
        return;
    }

    // Reassemble the full logical line under the cursor from its segments.
    let line_segments: Vec<&CanvasRow> = visible_lines
        .iter()
        .filter(|r| r.logical_line == cursor_pos.line)
        .collect();
    let full_text: String = line_segments.iter().map(|r| r.text.as_str()).collect();
    let chars: Vec<char> = full_text.chars().collect();
    if cursor_pos.col >= chars.len() {
        return;
    }
    let c = chars[cursor_pos.col];
    let is_opener = matches!(c, '(' | '[' | '{' | '<');
    let is_closer = matches!(c, ')' | ']' | '}' | '>');
    if !is_opener && !is_closer {
        return;
    }
    let target = match c {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '<' => '>',
        ')' => '(',
        ']' => '[',
        '}' => '{',
        '>' => '<',
        _ => return,
    };
    let forward = is_opener;

    // Depth-count scan for the matching partner on the same logical line.
    let match_col = if forward {
        let mut depth: isize = 1;
        let mut i = cursor_pos.col + 1;
        let mut found = None;
        while i < chars.len() && found.is_none() {
            if chars[i] == c {
                depth += 1;
            } else if chars[i] == target {
                depth -= 1;
                if depth == 0 {
                    found = Some(i);
                }
            }
            i += 1;
        }
        found
    } else {
        // Backward scan: check EVERY column including 0, so an opening
        // bracket at column 0 is always found (e.g. "(abc)" with cursor on
        // ')' at col 4 matches '(' at col 0).
        let mut depth: isize = 1;
        let mut found = None;
        for i in (0..cursor_pos.col).rev() {
            if chars[i] == c {
                depth += 1;
            } else if chars[i] == target {
                depth -= 1;
                if depth == 0 {
                    found = Some(i);
                    break;
                }
            }
        }
        found
    };

    let Some(match_col) = match_col else {
        return;
    };

    // Helper: visual row index for a given absolute char column on this
    // logical line. Uses the same inclusive-<= logic as find_cursor_row_idx so
    // the last segment (including EOL and blank lines) always matches.
    let row_for_col = |col: usize| -> Option<usize> {
        visible_lines.iter().enumerate().find_map(|(i, r)| {
            if r.logical_line != cursor_pos.line {
                return None;
            }
            let is_last_segment =
                i + 1 == visible_lines.len() || visible_lines[i + 1].logical_line != r.logical_line;
            let matches = if is_last_segment {
                col >= r.start_char && col <= r.end_char
            } else {
                col >= r.start_char && col < r.end_char
            };
            if matches { Some(i) } else { None }
        })
    };

    // Paint highlight on both brackets if they're visible in the viewport.
    for col in [cursor_pos.col, match_col] {
        let Some(i) = row_for_col(col) else {
            continue;
        };
        let row = &visible_lines[i];
        let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
        if row_y < origin_y || row_y >= origin_y + h {
            continue;
        }
        let (x, w) = row_x_for_col(code_x, row, shaped_lines.get(i), col, cell_w);
        // Background box.
        paint_quad(
            window,
            Bounds::new(point(px(x), px(row_y)), size(px(w), px(cell_h))),
            theme.bg_elevated,
        );
        // Bottom border accent.
        paint_quad(
            window,
            Bounds::new(point(px(x), px(row_y + cell_h - 1.0)), size(px(w), px(1.0))),
            theme.match_bracket,
        );
    }
}
