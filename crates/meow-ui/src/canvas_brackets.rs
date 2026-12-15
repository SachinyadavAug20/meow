use gpui::px;
use gpui::{Bounds, Window, point, size};

use meow_core::{HighlightSpan, Mode, Position};

use crate::canvas_painting::{TOP_PAD, paint_quad};
use crate::theme::Theme;

/// Matching bracket highlight background.
const MATCH_BRACKET_BG: u32 = 0x2b3352;

/// Paint matching bracket highlight boxes on both brackets when the cursor sits
/// on `()[]{}<>`. Uses `theme.match_bracket` for the bottom border and a subtle
/// background.
#[allow(clippy::too_many_arguments)]
pub fn paint_matching_brackets(
    window: &mut Window,
    cursor_pos: Position,
    vim_mode: Mode,
    visible_lines: &[(usize, String, Vec<HighlightSpan>)],
    code_x: f32,
    cell_w: f32,
    cell_h: f32,
    origin_y: f32,
    scroll_top: usize,
    h: f32,
    theme: &Theme,
) {
    if !matches!(
        vim_mode,
        Mode::Normal | Mode::Insert | Mode::Visual | Mode::VisualLine
    ) {
        return;
    }

    // Get the line text under the cursor from visible lines.
    let line_text = visible_lines
        .iter()
        .find(|(r, _, _)| *r == cursor_pos.line)
        .map(|(_, t, _)| t.as_str())
        .unwrap_or("");
    let chars: Vec<char> = line_text.chars().collect();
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

    // Depth-count scan for the matching partner on the same line.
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

    // Paint highlight on both brackets if they're visible in the viewport.
    for col in [cursor_pos.col, match_col] {
        let x = code_x + col as f32 * cell_w;
        let row_y = origin_y + TOP_PAD + (cursor_pos.line as f32 - scroll_top as f32) * cell_h;
        if row_y < origin_y || row_y >= origin_y + h {
            continue;
        }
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
