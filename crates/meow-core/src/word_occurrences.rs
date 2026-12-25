//! Pure-Rust word-under-cursor extraction.
//!
//! Zero dependencies — no `gpui`. Used by the editor canvas to draw a subtle
//! tint behind every visible occurrence of the word under the cursor, and by
//! the text-transforms feature to detect the word under cursor when no
//! selection is active.
//!
//! Visible-occurrence scanning lives in `word_occurrence_scanner`.

/// Lines longer than this are skipped for word-under-cursor detection to
/// avoid allocating a full char vector on minified/single-line files.
pub(crate) const MAX_WORD_LINE_LEN: usize = 10_000;

pub use crate::word_occurrence_scanner::find_visible_occurrences;

/// Extract the identifier spanning `col` within `line`.
///
/// An identifier is a maximal run of `char::is_alphanumeric()` or `'_'`.
/// Returns `(word, start_char_col, end_char_col)` where `end_char_col` is
/// exclusive. Returns `None` when:
/// - `col` is past the end of the line, or
/// - the character at `col` is not an identifier character (and `col` is not
///   trailing immediately after an identifier), or
/// - the extracted word has fewer than 2 characters, or
/// - the word is a digit-only token.
///
/// `col` is a character column. When `col` sits exactly on a boundary, the
/// word to the left (if any) wins; otherwise the word at/after `col` wins.
pub fn word_at_cursor(line: &str, col: usize) -> Option<(&str, usize, usize)> {
    // Skip word detection on extremely long lines to avoid allocating a full
    // char vector and scanning on minified/single-line files.
    if line.len() > MAX_WORD_LINE_LEN {
        return None;
    }
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    if n == 0 {
        return None;
    }
    let col = col.min(n);

    // Helper: is this char part of an identifier?
    fn is_id(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    // Find the start of the identifier run that covers or precedes `col`.
    // Scan left from `col` to find the run start.
    let mut start_char = col;
    while start_char > 0 && is_id(chars[start_char - 1]) {
        start_char -= 1;
    }
    // Find the end of the run.
    let mut end_char = start_char;
    while end_char < n && is_id(chars[end_char]) {
        end_char += 1;
    }

    // If there's no identifier run touching col, return None.
    if start_char == end_char {
        return None;
    }

    // Map char indices to byte offsets for safe slicing on multi-byte text.
    let mut byte_start = 0;
    let mut byte_end = 0;
    for (i, (bi, _)) in line.char_indices().enumerate() {
        if i == start_char {
            byte_start = bi;
        }
        if i == end_char {
            byte_end = bi;
            break;
        }
    }
    // If end_char == n, byte_end is the line length.
    if byte_end == 0 {
        byte_end = line.len();
    }

    let word = &line[byte_start..byte_end];
    // Ignore 1-character tokens and digit-only tokens (check char count).
    if word.chars().count() < 2 {
        return None;
    }
    if word.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    // Return true char columns.
    Some((word, start_char, end_char))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_at_cursor_middle_of_word() {
        let (w, s, e) = word_at_cursor("foobar", 3).expect("should find word");
        assert_eq!((w, s, e), ("foobar", 0, 6));
    }

    #[test]
    fn word_at_cursor_start_of_word() {
        let (w, s, e) = word_at_cursor("hello_world", 0).expect("should find word");
        assert_eq!((w, s, e), ("hello_world", 0, 11));
    }

    #[test]
    fn word_at_cursor_end_of_word() {
        let (w, s, e) = word_at_cursor("hello_world", 10).expect("should find word");
        assert_eq!((w, s, e), ("hello_world", 0, 11));
    }

    #[test]
    fn word_at_cursor_on_underscore() {
        let (w, s, e) = word_at_cursor("my_foo", 2).expect("should find word");
        assert_eq!((w, s, e), ("my_foo", 0, 6));
    }

    #[test]
    fn word_at_cursor_non_id_returns_none() {
        // Cursor on punctuation with an id word immediately to the left still
        // resolves to that left word (cursor-at-end-of-word). Truly empty /
        // non-adjacent positions return None.
        assert!(word_at_cursor("!@#", 1).is_none());
        assert!(word_at_cursor("", 0).is_none());
        assert!(word_at_cursor("  ", 1).is_none()); // only spaces
    }

    #[test]
    fn word_at_cursor_single_char_ignored() {
        assert!(word_at_cursor("a bc", 0).is_none()); // "a" is 1 char
        let (w, _, _) = word_at_cursor("a bc", 2).expect("should find bc");
        assert_eq!(w, "bc");
    }

    #[test]
    fn word_at_cursor_digit_only_ignored() {
        assert!(word_at_cursor("12345", 2).is_none());
        // But digits mixed with letters are fine.
        let (w, _, _) = word_at_cursor("a1b2", 1).expect("should find");
        assert_eq!(w, "a1b2");
    }

    #[test]
    fn word_at_cursor_past_end_clamps_to_trailing_word() {
        // Column past (or at) the end of the line clamps to the line end and
        // resolves to the trailing word (cursor-at-end-of-line use case).
        let (w, s, e) = word_at_cursor("foo", 10).expect("should find trailing word");
        assert_eq!((w, s, e), ("foo", 0, 3));
        let (w, s, e) = word_at_cursor("foo", 3).expect("col == len still finds word");
        assert_eq!((w, s, e), ("foo", 0, 3));
        // Empty line: nothing to clamp to.
        assert!(word_at_cursor("", 0).is_none());
    }

    #[test]
    fn word_at_cursor_trailing_after_word() {
        // col == end of "foo" (3) with a space after: "foo " -> the word "foo"
        // to the left wins because we scan left first.
        let (w, s, e) = word_at_cursor("foo ", 3).expect("should find foo");
        assert_eq!((w, s, e), ("foo", 0, 3));
    }

    #[test]
    fn find_occurrences_exact_whole_word() {
        let lines = [
            "foobar foo",
            "foo",
            "my_foo",
            "foo1",
            "1foo",
            "foo_",
            "_foo",
        ];
        let occ = find_visible_occurrences(&lines, "foo", 200);
        // "foobar foo": foo at col 7 (bounded by space before, end after)
        // "my_foo": foo at col 3? m-y-_-f-o-o — "foo" starts at col 3 but left
        //   boundary is '_' which is an id char -> NOT a match.
        // "foo1": right boundary '1' is id char -> NOT a match.
        // "1foo": left boundary '1' -> NOT a match.
        // "foo_": right boundary '_' -> NOT a match.
        // "_foo": left boundary '_' -> NOT a match.
        let expected: Vec<(usize, usize, usize)> = vec![(0, 7, 10), (1, 0, 3)];
        assert_eq!(occ, expected);
    }

    #[test]
    fn find_occurrences_underscore_word() {
        let lines = ["my_foo_bar my_foo", "my_foo"];
        let occ = find_visible_occurrences(&lines, "my_foo", 200);
        // Line 0: first "my_foo" (cols 0-6) is followed by '_' (id char) -> no
        // match; second "my_foo" (cols 11-17) bounded by space and EOL -> match.
        // Line 1: "my_foo" at 0-6, EOL boundary -> match.
        let expected: Vec<(usize, usize, usize)> = vec![(0, 11, 17), (1, 0, 6)];
        assert_eq!(occ, expected);
    }

    #[test]
    fn find_occurrences_max_matches_cap() {
        let lines = ["foo foo foo foo foo"];
        let occ = find_visible_occurrences(&lines, "foo", 3);
        assert_eq!(occ.len(), 3);
    }

    #[test]
    fn find_occurrences_empty_word() {
        let lines = ["foo foo"];
        assert!(find_visible_occurrences(&lines, "", 200).is_empty());
    }

    #[test]
    fn find_occurrences_line_boundaries() {
        // Match at very start and very end of line.
        let lines = ["foo", "bar foo", "foo bar"];
        let occ = find_visible_occurrences(&lines, "foo", 200);
        let expected: Vec<(usize, usize, usize)> = vec![(0, 0, 3), (1, 4, 7), (2, 0, 3)];
        assert_eq!(occ, expected);
    }

    #[test]
    fn word_at_cursor_utf8_multi_byte() {
        // "caféLatte" — multi-byte 'é' (2 bytes in UTF-8).
        let (w, s, e) = word_at_cursor("caféLatte", 5).expect("should find caféLatte");
        assert_eq!(w, "caféLatte");
        assert_eq!((s, e), (0, 9)); // 9 char columns
        // Byte offsets differ from char offsets due to multi-byte 'é'.
        assert!(s < e);
    }

    #[test]
    fn word_at_cursor_utf8_leading_multi_byte() {
        // "é_foo" — starts with multi-byte 'é'.
        let (w, s, e) = word_at_cursor("é_foo", 2).expect("should find é_foo");
        assert_eq!(w, "é_foo");
        assert_eq!((s, e), (0, 5)); // 5 char columns
    }

    #[test]
    fn find_visible_occurrences_utf8() {
        let lines = ["caféLatte au lait", "caféLatte", "caféLatte1"];
        let occ = find_visible_occurrences(&lines, "caféLatte", 200);
        // Line 0: "caféLatte" at col 0 (bounded by start and space).
        // Line 1: "caféLatte" at col 0 (EOL boundary).
        // Line 2: "caféLatte1" — right boundary '1' is id char → no match.
        let expected: Vec<(usize, usize, usize)> = vec![(0, 0, 9), (1, 0, 9)];
        assert_eq!(occ, expected);
    }

    #[test]
    fn word_at_cursor_utf8_nbsp() {
        // "\u{00a0}let x = 1;" — NBSP is whitespace, not an id char.
        let (w, s, e) = word_at_cursor("\u{00a0}let x = 1;", 2).expect("should find let");
        assert_eq!(w, "let");
        assert_eq!((s, e), (1, 4)); // after NBSP (1 byte), "let" is chars 1-4
    }
}
