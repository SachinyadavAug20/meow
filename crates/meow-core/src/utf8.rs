//! UTF-8 safe byte-index helpers for the editor.
//! All cursor columns and selection ranges in meow are character-based, but
//! syntax spans and `TextRun` lengths are byte-based. These helpers convert
//! between the two safely, never panicking on multi-byte characters.

/// Convert a character column to a byte index within `s`, clamped safely to a
/// valid char boundary (never past `s.len()`).
///
/// Returns `s.len()` when `char_col` is at or past the end of the string.
pub fn char_col_to_byte_idx(s: &str, char_col: usize) -> usize {
    s.char_indices()
        .nth(char_col)
        .map(|(byte_idx, _)| byte_idx)
        .unwrap_or(s.len())
}

/// Snap `byte_idx` down to the nearest valid char boundary in `s`.
///
/// If `byte_idx` is already on a char boundary it is returned unchanged.
/// Otherwise it is decremented until `s.is_char_boundary(byte_idx)` is true,
/// clamped to `[0, s.len()]`. This guarantees slicing `s[..idx]` or
/// `s[idx..]` can never panic due to a non-char-boundary index.
pub fn clamp_char_boundary(s: &str, mut byte_idx: usize) -> usize {
    byte_idx = byte_idx.min(s.len());
    while byte_idx > 0 && !s.is_char_boundary(byte_idx) {
        byte_idx -= 1;
    }
    byte_idx
}

/// Convert a byte index to a character column within `s`.
///
/// Returns the number of complete chars before `byte_idx`, clamped to the
/// char count of `s`.
pub fn byte_idx_to_char_col(s: &str, byte_idx: usize) -> usize {
    let safe = clamp_char_boundary(s, byte_idx);
    s[..safe].chars().count()
}

/// Returns `true` if `byte_idx` is a valid char boundary in `s` (including 0
/// and `s.len()`).
pub fn is_char_boundary(s: &str, byte_idx: usize) -> bool {
    byte_idx <= s.len() && s.is_char_boundary(byte_idx)
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNICODE_LINE: &str = "foo — bar → baz ▸ 🦀 日本語";

    #[test]
    fn char_col_to_byte_idx_ascii() {
        let s = "hello";
        assert_eq!(char_col_to_byte_idx(s, 0), 0);
        assert_eq!(char_col_to_byte_idx(s, 2), 2);
        assert_eq!(char_col_to_byte_idx(s, 5), 5);
        assert_eq!(char_col_to_byte_idx(s, 999), 5); // clamped to len
    }

    #[test]
    fn char_col_to_byte_idx_multibyte() {
        let s = UNICODE_LINE;
        // 'f','o','o',' ' = 4 chars → byte 4
        assert_eq!(char_col_to_byte_idx(s, 4), 4);
        // '—' is bytes 4..6 (3 bytes), char col 4 → byte 4
        assert_eq!(char_col_to_byte_idx(s, 4), 4);
        // char col 5 is ' ' after '—' → byte 7
        assert_eq!(char_col_to_byte_idx(s, 5), 7);
        // Past end → len
        assert_eq!(char_col_to_byte_idx(s, s.chars().count() + 100), s.len());
    }

    #[test]
    fn clamp_char_boundary_never_panics() {
        let s = UNICODE_LINE;
        // '—' occupies bytes 4..6. Byte 5 is inside it → snap down to 4.
        assert_eq!(clamp_char_boundary(s, 5), 4);
        // Byte 6 is the last byte of '—' → snap down to 4.
        assert_eq!(clamp_char_boundary(s, 6), 4);
        // Byte 7 is ' ' after '—', already a boundary.
        assert_eq!(clamp_char_boundary(s, 7), 7);
        assert_eq!(clamp_char_boundary(s, 0), 0);
        assert_eq!(clamp_char_boundary(s, s.len()), s.len());
        // Out of range clamps to len
        assert_eq!(clamp_char_boundary(s, s.len() + 100), s.len());
    }

    #[test]
    fn byte_idx_to_char_col_roundtrip() {
        let s = UNICODE_LINE;
        for col in 0..=s.chars().count() {
            let byte = char_col_to_byte_idx(s, col);
            assert_eq!(byte_idx_to_char_col(s, byte), col);
        }
    }

    #[test]
    fn slicing_never_panics_with_clamp() {
        let s = UNICODE_LINE;
        // Simulate the canvas painting pattern: slice [last_end..span_end_byte]
        // where span_end_byte might be inside a multi-byte char.
        for bad_idx in 0..=s.len() {
            let safe = clamp_char_boundary(s, bad_idx);
            // This must not panic:
            let _ = &s[..safe];
            let _ = &s[safe..];
            let _ = byte_idx_to_char_col(s, bad_idx);
        }
    }
}
