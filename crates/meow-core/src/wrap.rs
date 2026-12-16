//! Pure soft line-wrap layout engine.
//!
//! Wrapping is purely visual: the logical `Buffer` (lines, cursor `(line, col)`,
//! undo, syntax spans, etc.) is untouched. A logical line is expanded into one or
//! more `VisualRow` segments, each spanning at most `max_cols` characters.
//!
//! # Coordinate spaces
//! - **Logical:** `(line, char_col)` — cursor/selection positions in the buffer.
//! - **Visual:** `screen_row` — a painted row on screen. One logical line may
//!   occupy multiple visual rows when it wraps.

use crate::utf8::char_col_to_byte_idx;

/// One visual (wrapped) row within a logical line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisualRow {
    /// Index of the logical line this row belongs to.
    pub logical_line: usize,
    /// Character index (within the logical line) where this segment starts.
    pub start_char: usize,
    /// Character index (exclusive) where this segment ends.
    pub end_char: usize,
    /// `true` for the first segment of the logical line — this row paints the
    /// line number (exact Neovim behavior: continuation rows leave the gutter blank).
    pub is_first_segment: bool,
}

impl VisualRow {
    /// The number of characters this segment spans.
    pub fn len(self) -> usize {
        self.end_char.saturating_sub(self.start_char)
    }
    pub fn is_empty(self) -> bool {
        self.start_char == self.end_char
    }
}

/// Split a logical line into visual segments of at most `max_cols` characters.
///
/// - Empty line → `vec![(0, 0)]` (a single empty segment).
/// - `max_cols == 0` → the whole line as one segment `[(0, char_count)]`.
/// - Splits only on safe UTF-8 char boundaries (never mid-character).
/// - By default splits at hard character limits; use [`crate::wrap_words::wrap_line_words`]
///   for word-boundary-aware soft wrap that avoids mid-word breaks.
pub fn wrap_line(line: &str, max_cols: usize) -> Vec<(usize, usize)> {
    let char_count = line.chars().count();
    if char_count == 0 {
        return vec![(0, 0)];
    }
    if max_cols == 0 {
        return vec![(0, char_count)];
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut seg_start = 0usize;
    while seg_start < char_count {
        let seg_end = (seg_start + max_cols).min(char_count);
        out.push((seg_start, seg_end));
        seg_start = seg_end;
    }
    out
}

/// Byte offset of the char at char index `char_idx`, clamped to `line.len()`.
#[inline]
pub fn char_to_byte(line: &str, char_idx: usize) -> usize {
    char_col_to_byte_idx(line, char_idx)
}

/// Given a cursor at `char_col` on a wrapped logical line, find which visual
/// segment contains it and the char offset within that segment.
///
/// Returns `(segment_index, offset_within_segment)`. Returns `None` when
/// `char_col` is past the end of the line.
pub fn cursor_to_visual_segment(
    line: &str,
    max_cols: usize,
    char_col: usize,
) -> Option<(usize, usize)> {
    let char_count = line.chars().count();
    if char_col >= char_count {
        return None;
    }
    for (i, (start, end)) in wrap_line(line, max_cols).iter().enumerate() {
        if char_col < *end {
            return Some((i, char_col - start));
        }
    }
    None
}

/// Map a visual row back to its logical line and starting char column.
pub fn visual_row_to_logical(row: VisualRow) -> (usize, usize) {
    (row.logical_line, row.start_char)
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNICODE_LINE: &str =
        "pub fn flistxattr(path: &Path, attrs: &mut [Attr]) -> io::Result<()> — → 🦀 日本語";

    #[test]
    fn wrap_short_line_fits_one_segment() {
        let segs = wrap_line("hello", 80);
        assert_eq!(segs, vec![(0, 5)]);
    }

    #[test]
    fn wrap_exact_width_line_one_segment() {
        let segs = wrap_line("hello", 5);
        assert_eq!(segs, vec![(0, 5)]);
    }

    #[test]
    fn wrap_multi_segment_250_chars() {
        let long = "x".repeat(250);
        let segs = wrap_line(&long, 80);
        assert_eq!(segs, vec![(0, 80), (80, 160), (160, 240), (240, 250)]);
        assert_eq!(segs.len(), 4);
    }

    #[test]
    fn wrap_empty_line() {
        let segs = wrap_line("", 80);
        assert_eq!(segs, vec![(0, 0)]);
    }

    #[test]
    fn wrap_max_cols_zero_returns_full_line() {
        let segs = wrap_line("hello world", 0);
        assert_eq!(segs, vec![(0, 11)]);
    }

    #[test]
    fn wrap_multi_byte_safe_boundaries() {
        // "—" is 3 bytes, "→" is 3 bytes, "🦀" is 4 bytes, "日本語" is 9 bytes.
        let segs = wrap_line(UNICODE_LINE, 10);
        // Each segment must end on a char boundary; re-slicing must not panic.
        for (start, end) in &segs {
            let b_start = char_to_byte(UNICODE_LINE, *start);
            let b_end = char_to_byte(UNICODE_LINE, *end);
            let _ = &UNICODE_LINE[b_start..b_end];
        }
        // Concatenating all segments must reconstruct the original line.
        let rebuilt: String = segs
            .iter()
            .map(|(s, e)| {
                let bs = char_to_byte(UNICODE_LINE, *s);
                let be = char_to_byte(UNICODE_LINE, *e);
                &UNICODE_LINE[bs..be]
            })
            .collect();
        assert_eq!(rebuilt, UNICODE_LINE);
        // No segment exceeds 10 chars.
        for (s, e) in &segs {
            assert!(e - s <= 10);
        }
    }

    #[test]
    fn cursor_to_visual_segment_first_segment() {
        let line = "hello world";
        assert_eq!(cursor_to_visual_segment(line, 100, 0), Some((0, 0)));
        assert_eq!(cursor_to_visual_segment(line, 100, 5), Some((0, 5)));
    }

    #[test]
    fn cursor_to_visual_segment_wrapped() {
        let line = "hello world this is a test";
        // max_cols=5: segments [0,5),[5,10),[10,15),[15,20),[20,24)
        assert_eq!(cursor_to_visual_segment(line, 5, 0), Some((0, 0)));
        assert_eq!(cursor_to_visual_segment(line, 5, 3), Some((0, 3)));
        assert_eq!(cursor_to_visual_segment(line, 5, 5), Some((1, 0)));
        assert_eq!(cursor_to_visual_segment(line, 5, 7), Some((1, 2)));
        assert_eq!(cursor_to_visual_segment(line, 5, 23), Some((4, 3)));
    }

    #[test]
    fn cursor_to_visual_segment_past_end_none() {
        let line = "hi";
        assert_eq!(cursor_to_visual_segment(line, 10, 2), None);
        assert_eq!(cursor_to_visual_segment(line, 10, 99), None);
    }

    #[test]
    fn visual_row_to_logical_roundtrip() {
        let row = VisualRow {
            logical_line: 7,
            start_char: 12,
            end_char: 20,
            is_first_segment: true,
        };
        assert_eq!(visual_row_to_logical(row), (7, 12));
    }

    #[test]
    fn visual_row_len_and_empty() {
        let row = VisualRow {
            logical_line: 0,
            start_char: 5,
            end_char: 10,
            is_first_segment: false,
        };
        assert_eq!(row.len(), 5);
        assert!(!row.is_empty());
        let empty = VisualRow {
            logical_line: 0,
            start_char: 3,
            end_char: 3,
            is_first_segment: true,
        };
        assert_eq!(empty.len(), 0);
        assert!(empty.is_empty());
    }
}
