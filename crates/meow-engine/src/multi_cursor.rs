//! Buffer-aware multi-cursor operations.
//!
//! Pure over `meow_core::Buffer` (no GUI). Implements VS Code-style
//! `Ctrl+D` (add next occurrence), `Ctrl+Shift+L` (select all occurrences),
//! and `Alt+Click` (toggle cursor at a position).

use meow_core::multi_cursor::{CursorRange, MultiCursor};
use meow_core::{Buffer, Position};

/// A character is a "word character" for whole-word selection.
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The keyword word at `pos`, expanding left and right over word characters.
/// Returns `None` when the buffer is empty or `pos` is on the final newline.
pub fn word_at(buf: &Buffer, pos: Position) -> Option<String> {
    let line = pos.line.min(buf.line_count().saturating_sub(1));
    let line_str = buf.line_str(line).unwrap_or_default();
    let chars: Vec<char> = line_str.chars().collect();
    let col = pos.col.min(chars.len().saturating_sub(1));
    if chars.is_empty() {
        return None;
    }
    // Cursor on a non-word character: select that single character.
    if !is_word_char(chars[col]) {
        return Some(chars[col].to_string());
    }
    // Expand left and right over word characters.
    let mut start = col;
    while start > 0 && is_word_char(chars[start - 1]) {
        start -= 1;
    }
    let mut end = col;
    while end < chars.len() && is_word_char(chars[end]) {
        end += 1;
    }
    Some(chars[start..end].iter().collect::<String>())
}

/// All non-overlapping character-column start positions of `needle` within
/// `line`, scanned left to right.
fn occurrences_in_line(line: &str, needle: &str) -> Vec<usize> {
    if needle.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<usize> = Vec::new();
    let mut byte_start = 0usize;
    while let Some(pos) = line[byte_start..].find(needle) {
        let abs_byte = byte_start + pos;
        // Char column of the match start (UTF-8 safe).
        out.push(line[..abs_byte].chars().count());
        byte_start = abs_byte + needle.len();
    }
    out
}

/// All occurrences of `needle` in the buffer as `(line, char_col)` positions.
fn all_occurrences(buf: &Buffer, needle: &str) -> Vec<Position> {
    let mut out: Vec<Position> = Vec::new();
    for line in 0..buf.line_count() {
        let line_str = buf.line_str(line).unwrap_or_default();
        for col in occurrences_in_line(&line_str, needle) {
            out.push(Position { line, col });
        }
    }
    out
}

/// The document order of two positions.
fn pos_after(a: Position, b: Position) -> bool {
    a.line > b.line || (a.line == b.line && a.col >= b.col)
}

/// The next occurrence of `needle` at or after `start`, wrapping around the
/// document. Skips an occurrence whose start equals `start` when `skip_current`
/// is set (so repeated `Ctrl+D` advances rather than re-selecting).
fn next_occurrence(
    buf: &Buffer,
    needle: &str,
    start: Position,
    skip_current: bool,
) -> Option<Position> {
    let occ = all_occurrences(buf, needle);
    if occ.is_empty() {
        return None;
    }
    let mut ahead: Vec<&Position> = occ
        .iter()
        .filter(|p| {
            let after = pos_after(**p, start);
            after && (!skip_current || **p != start)
        })
        .collect();
    if ahead.is_empty() {
        ahead = occ.iter().collect();
    }
    ahead.into_iter().min_by(|a, b| a.cmp(b)).cloned()
}

/// Select the word under the primary cursor, or add the next occurrence of the
/// current selection text (VS Code `Ctrl+D`).
///
/// - Empty selection: select the word under the cursor (replacing the primary
///   range).
/// - Non-empty selection: add the next occurrence of the selected text as a new
///   cursor/selection (skipping the current one), wrapping around the document.
pub fn add_next_occurrence(buf: &Buffer, mc: &mut MultiCursor) {
    let primary = mc.primary_head();
    let current = mc.primary();
    let selection_text = if current.is_empty() {
        // No selection: select the word under the cursor.
        match word_at(buf, primary) {
            Some(w) if !w.is_empty() => w,
            _ => return,
        }
    } else {
        // Selection exists: find the next occurrence of the selected text.
        let text = buf.text_between(current.start(), current.end());
        if text.is_empty() {
            return;
        }
        text
    };

    let start = if current.is_empty() {
        // The word under the cursor: find where it begins.
        find_word_start(buf, primary, &selection_text)
    } else {
        next_occurrence(buf, &selection_text, primary, true)
    };
    let Some(start) = start else {
        return;
    };
    let end_col = start.col + selection_text.chars().count();
    let end = Position {
        line: start.line,
        col: end_col,
    };
    let range = CursorRange::new(start, end);

    if current.is_empty() {
        // Replace the primary range with the word selection.
        mc.collapse_to_range(range);
    } else if mc.add_range(range) {
        // New occurrence becomes the primary cursor.
        mc.primary = mc.len().saturating_sub(1);
    }
}

/// Start position of the word containing `pos` (expands left over word chars).
fn find_word_start(buf: &Buffer, pos: Position, _needle: &str) -> Option<Position> {
    let line = pos.line.min(buf.line_count().saturating_sub(1));
    let line_str = buf.line_str(line).unwrap_or_default();
    let chars: Vec<char> = line_str.chars().collect();
    let col = pos.col.min(chars.len().saturating_sub(1));
    if chars.is_empty() || !is_word_char(chars[col]) {
        return None;
    }
    let mut start = col;
    while start > 0 && is_word_char(chars[start - 1]) {
        start -= 1;
    }
    Some(Position { line, col: start })
}

/// Select every occurrence of the current word/selection in the buffer
/// (VS Code `Ctrl+Shift+L`).
pub fn select_all_occurrences(buf: &Buffer, mc: &mut MultiCursor) {
    let current = mc.primary();
    let needle = if current.is_empty() {
        match word_at(buf, mc.primary_head()) {
            Some(w) if !w.is_empty() => w,
            _ => return,
        }
    } else {
        let text = buf.text_between(current.start(), current.end());
        if text.is_empty() {
            return;
        }
        text
    };

    let mut ranges: Vec<CursorRange> = Vec::new();
    for start in all_occurrences(buf, &needle) {
        let end_col = start.col + needle.chars().count();
        let end = Position {
            line: start.line,
            col: end_col,
        };
        let range = CursorRange::new(start, end);
        if ranges.iter().all(|r| !overlaps(*r, range)) {
            ranges.push(range);
        }
    }
    if ranges.is_empty() {
        return;
    }
    // Primary: the occurrence closest to (and not before) the current head.
    let head = mc.primary_head();
    let primary = ranges
        .iter()
        .position(|r| pos_after(r.head, head) || r.head == head)
        .unwrap_or(0);
    mc.ranges = ranges;
    mc.primary = primary.min(mc.ranges.len() - 1);
}

/// Toggle a cursor at `pos`: add it if no cursor sits there, otherwise remove
/// the cursor closest to `pos` (VS Code `Alt+Click`).
pub fn toggle_cursor_at(buf: &Buffer, mc: &mut MultiCursor, pos: Position) {
    // Clamp to valid document position.
    let pos = buf.clamp_pos(pos, true);
    let existing = mc
        .ranges
        .iter()
        .position(|r| r.head == pos || r.anchor == pos);
    match existing {
        Some(index) => {
            mc.remove_at(index);
        }
        None => {
            let range = CursorRange::caret(pos);
            if !mc.add_range(range) {
                // Overlaps an existing range; remove that one instead.
                if let Some(index) = mc.ranges.iter().position(|r| overlaps(*r, range)) {
                    mc.remove_at(index);
                }
            }
        }
    }
}

/// Collapse all cursors back to the single primary cursor at `pos`.
pub fn collapse_to_primary(buf: &Buffer, mc: &mut MultiCursor, pos: Position) {
    mc.collapse_to_primary(buf.clamp_pos(pos, true));
}
/// Returns `true` if two ranges share any character positions.
fn overlaps(a: CursorRange, b: CursorRange) -> bool {
    let a_start = a.start();
    let a_end = a.end();
    let b_start = b.start();
    let b_end = b.end();
    let a_before_b = !a_end.after_or_equal(b_start);
    let b_before_a = !b_end.after_or_equal(a_start);
    !(a_before_b || b_before_a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use meow_core::Buffer;

    fn buf_with(text: &str) -> Buffer {
        let mut buf = Buffer::empty();
        buf.insert_str(Position::origin(), text);
        buf
    }

    #[test]
    fn word_at_returns_keyword_word() {
        let buf = buf_with("foobar baz");
        assert_eq!(
            word_at(&buf, Position { line: 0, col: 2 }),
            Some("foobar".to_string())
        );
    }

    #[test]
    fn add_next_occurrence_selects_word_then_next() {
        let buf = buf_with("foo foo foo");
        let mut mc = MultiCursor::single(Position { line: 0, col: 1 });
        // First press: select the word under cursor.
        add_next_occurrence(&buf, &mut mc);
        assert_eq!(mc.len(), 1);
        assert_eq!(mc.primary().head(), Position { line: 0, col: 3 });
        // Second press: add the next occurrence.
        add_next_occurrence(&buf, &mut mc);
        assert_eq!(mc.len(), 2);
        assert_eq!(mc.primary_head(), Position { line: 0, col: 7 });
    }

    #[test]
    fn select_all_occurrences_adds_all() {
        let buf = buf_with("foo bar foo");
        let mut mc = MultiCursor::single(Position { line: 0, col: 1 });
        select_all_occurrences(&buf, &mut mc);
        assert_eq!(mc.len(), 2);
    }

    #[test]
    fn toggle_cursor_at_adds_and_removes() {
        let buf = buf_with("abc");
        let mut mc = MultiCursor::single(Position { line: 0, col: 0 });
        toggle_cursor_at(&buf, &mut mc, Position { line: 0, col: 2 });
        assert_eq!(mc.len(), 2);
        toggle_cursor_at(&buf, &mut mc, Position { line: 0, col: 2 });
        assert_eq!(mc.len(), 1);
    }
}
