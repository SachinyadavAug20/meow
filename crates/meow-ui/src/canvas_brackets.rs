use gpui::px;
use gpui::{Bounds, Window, point, size};

use meow_core::{Mode, Position};

use crate::canvas_painting::{TOP_PAD, paint_quad};
use crate::canvas_row::CanvasRow;
use crate::theme::Theme;

/// Matching bracket highlight background.
const MATCH_BRACKET_BG: u32 = 0x2b3352;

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
        let mut depth: isize = 1;
        let mut i = cursor_pos.col.saturating_sub(1);
        let mut found = None;
        while found.is_none() {
            if i >= cursor_pos.col || i == 0 {
                break;
            }
            if chars[i] == c {
                depth += 1;
            } else if chars[i] == target {
                depth -= 1;
                if depth == 0 {
                    found = Some(i);
                }
            }
            i -= 1;
        }
        found
    };

    let Some(match_col) = match_col else {
        return;
    };

    // Helper: visual row index + row y for a given absolute char column on this
    // logical line.
    let row_for_col = |col: usize| -> Option<(usize, f32)> {
        visible_lines.iter().enumerate().find_map(|(i, r)| {
            if r.logical_line == cursor_pos.line && col >= r.start_char && col < r.end_char {
                let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
                Some((i, row_y))
            } else {
                None
            }
        })
    };

    // Paint highlight on both brackets if they're visible in the viewport.
    for col in [cursor_pos.col, match_col] {
        let Some((_i, row_y)) = row_for_col(col) else {
            continue;
        };
        if row_y < origin_y || row_y >= origin_y + h {
            continue;
        }
        let x = code_x + col as f32 * cell_w;
        // Background box.
        paint_quad(
            window,
            Bounds::new(point(px(x), px(row_y)), size(px(cell_w), px(cell_h))),
            MATCH_BRACKET_BG,
        );
        // Bottom border accent.
        paint_quad(
            window,
            Bounds::new(
                point(px(x), px(row_y + cell_h - 1.0)),
                size(px(cell_w), px(1.0)),
            ),
            theme.match_bracket,
        );
    }
}
