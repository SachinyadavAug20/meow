use gpui::{App, ShapedLine, Window};

use crate::canvas::canvas_cursor_paint::paint_cursor;
use crate::canvas::canvas_painting::TOP_PAD;
use crate::canvas::canvas_row::CanvasRow;
use crate::theme::Theme;
use meow_core::{Mode, Position};

/// Safely convert a character column index to a UTF-8 byte offset within `text`,
/// clamped to `text.len()` so it never panics on multi-byte characters or
/// out-of-range columns.
fn col_to_byte_offset(text: &str, char_col: usize) -> usize {
    text.char_indices()
        .nth(char_col)
        .map(|(byte_idx, _)| byte_idx)
        .unwrap_or(text.len())
}

/// Return the pixel X and glyph width for an absolute character column on a
/// visual row, pixel-locked to the shaped glyph geometry via
/// `ShapedLine::x_for_index`. This eliminates the drift between `col * cell_w`
/// and the actual shaped glyph position that caused ghost double characters
/// and misaligned bracket highlights.
///
/// Returns `(x_px, glyph_w_px)`. Falls back to `cell_w` grid math for empty
/// lines or rows without a shaped line.
pub fn row_x_for_col(
    code_x: f32,
    row: &CanvasRow,
    shaped: Option<&ShapedLine>,
    abs_col: usize,
    cell_w: f32,
) -> (f32, f32) {
    let local_col = abs_col.saturating_sub(row.start_char);
    if let Some(shaped) = shaped
        && !shaped.text.is_empty()
    {
        let byte_start = col_to_byte_offset(&shaped.text, local_col);
        let x = code_x + shaped.x_for_index(byte_start).to_f64() as f32;
        let char_count = shaped.text.chars().count();
        let w = if local_col < char_count {
            let byte_end = col_to_byte_offset(&shaped.text, local_col + 1);
            let w = (shaped.x_for_index(byte_end) - shaped.x_for_index(byte_start)).to_f64() as f32;
            w.max(cell_w)
        } else {
            cell_w
        };
        (x, w)
    } else {
        (code_x + local_col as f32 * cell_w, cell_w)
    }
}

/// Find the visual row index that contains the cursor, for the cursorline
/// highlight, cursor paint, and bracket highlight.
///
/// Unlike the old `position()` scan, this treats the **last segment of each
/// logical line** (which includes ALL single-row lines and ALL empty lines) as
/// matching `cursor_pos.col <= r.end_char` (inclusive). So:
/// - Blank/empty lines (`start_char == 0, end_char == 0, col == 0`) always
///   resolve to `Some(idx)` — the cursor never vanishes when moving across
///   empty lines.
/// - Insert mode at EOL (`col == line_len == r.end_char`) always resolves to
///   `Some(idx)` — the beam never vanishes while typing at end of line.
/// - Wrapped multi-segment lines route `col == seg0.end_char` to segment 1,
///   and `col == last_seg.end_char` to the last segment.
///
/// Falls back to the last visible segment of `cursor_pos.line` if the column
/// is slightly clamped, so a visible cursor line can NEVER lose its cursor or
/// active-line highlight.
pub fn find_cursor_row_idx(visible_lines: &[CanvasRow], cursor_pos: Position) -> Option<usize> {
    let mut last_match: Option<usize> = None;

    for (i, r) in visible_lines.iter().enumerate() {
        if r.logical_line != cursor_pos.line {
            continue;
        }
        last_match = Some(i); // remember the last segment of this logical line

        let is_last_segment =
            i + 1 == visible_lines.len() || visible_lines[i + 1].logical_line != r.logical_line;

        if is_last_segment {
            // Last segment (incl. all single-row lines and ALL empty lines):
            // inclusive <= so EOL and blank lines match.
            if cursor_pos.col >= r.start_char && cursor_pos.col <= r.end_char {
                return Some(i);
            }
        } else {
            // Non-last wrapped segment: exclusive <.
            if cursor_pos.col >= r.start_char && cursor_pos.col < r.end_char {
                return Some(i);
            }
        }
    }

    last_match
}

/// Paint the editor text cursor: locate the cursor row, compute its position,
/// and delegate to [`paint_cursor`] which handles solid vs hollow rendering
/// based on `editor_active`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_editor_cursor(
    window: &mut Window,
    cx: &mut App,
    visible_lines: &[CanvasRow],
    shaped_lines: &[ShapedLine],
    cursor_pos: Position,
    cell_w: f32,
    cell_h: f32,
    code_x: f32,
    origin_y: f32,
    line_count: usize,
    vim_mode: Mode,
    cursor_visible: bool,
    theme: &Theme,
    font: &gpui::Font,
    editor_active: bool,
) {
    let Some(cursor_row_idx) = find_cursor_row_idx(visible_lines, cursor_pos) else {
        return;
    };
    let row = &visible_lines[cursor_row_idx];
    let (cursor_x, cursor_w) = row_x_for_col(
        code_x,
        row,
        shaped_lines.get(cursor_row_idx),
        cursor_pos.col,
        cell_w,
    );
    let cursor_y = origin_y + TOP_PAD + (cursor_row_idx as f32) * cell_h;
    let cursor_row = Some(row);
    paint_cursor(
        window,
        cx,
        cursor_x,
        cursor_y,
        cursor_w,
        cell_h,
        crate::canvas::canvas_painting::FONT_SIZE,
        vim_mode,
        cursor_visible,
        line_count,
        cursor_row,
        cursor_pos,
        theme,
        font,
        editor_active,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use meow_core::Position;

    fn blank_row(logical_line: usize) -> CanvasRow {
        CanvasRow {
            logical_line,
            start_char: 0,
            end_char: 0,
            text: String::new(),
            spans: Vec::new(),
            is_first_segment: true,
        }
    }

    fn text_row(logical_line: usize, start_char: usize, end_char: usize, text: &str) -> CanvasRow {
        CanvasRow {
            logical_line,
            start_char,
            end_char,
            text: text.to_string(),
            spans: Vec::new(),
            is_first_segment: true,
        }
    }

    /// Blank line: start_char == end_char == 0, col == 0 must resolve to Some.
    #[test]
    fn find_cursor_row_idx_blank_line() {
        let rows = vec![blank_row(0), blank_row(1), blank_row(2)];
        let pos = Position { line: 1, col: 0 };
        assert_eq!(find_cursor_row_idx(&rows, pos), Some(1));
    }

    /// Insert-mode EOL: col == line_len == end_char must resolve to Some.
    #[test]
    fn find_cursor_row_idx_insert_eol() {
        let rows = vec![text_row(0, 0, 17, "version = \"0.1.0\"")];
        let pos = Position { line: 0, col: 17 };
        assert_eq!(find_cursor_row_idx(&rows, pos), Some(0));
    }

    /// Empty 1-line buffer: blank line with col 0 resolves to Some.
    #[test]
    fn find_cursor_row_idx_empty_single_line_buffer() {
        let rows = vec![blank_row(0)];
        let pos = Position { line: 0, col: 0 };
        assert_eq!(find_cursor_row_idx(&rows, pos), Some(0));
    }

    /// Wrapped continuation rows: cursor on the last segment matches inclusive.
    #[test]
    fn find_cursor_row_idx_wrapped_continuation() {
        let seg0 = CanvasRow {
            logical_line: 0,
            start_char: 0,
            end_char: 10,
            text: "hello worl".to_string(),
            spans: Vec::new(),
            is_first_segment: true,
        };
        let seg1 = CanvasRow {
            logical_line: 0,
            start_char: 10,
            end_char: 20,
            text: "d beautiful".to_string(),
            spans: Vec::new(),
            is_first_segment: false,
        };
        let rows = vec![seg0, seg1];
        // Cursor at end of line (col 20) lands on last segment.
        assert_eq!(
            find_cursor_row_idx(&rows, Position { line: 0, col: 20 }),
            Some(1)
        );
        // Cursor past end-of-line (transient clamping lag) still lands on last segment.
        assert_eq!(
            find_cursor_row_idx(&rows, Position { line: 0, col: 21 }),
            Some(1)
        );
        // Cursor in the middle of the second segment.
        assert_eq!(
            find_cursor_row_idx(&rows, Position { line: 0, col: 15 }),
            Some(1)
        );
    }

    /// Cursor on a visible line always returns Some (never None when line is visible).
    #[test]
    fn find_cursor_row_idx_never_none_for_visible_line() {
        let rows = vec![blank_row(0), text_row(1, 0, 5, "hello"), blank_row(2)];
        assert_eq!(
            find_cursor_row_idx(&rows, Position { line: 0, col: 0 }),
            Some(0)
        );
        assert_eq!(
            find_cursor_row_idx(&rows, Position { line: 1, col: 5 }),
            Some(1)
        );
        assert_eq!(
            find_cursor_row_idx(&rows, Position { line: 2, col: 0 }),
            Some(2)
        );
    }
}
