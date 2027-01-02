//! Current-token extraction for local completion.
//! Extracted from `local_complete.rs` to keep that file under the LOC cap.

/// Current identifier token at `char_col` within a single `line`.
///
/// Returns the maximal run of identifier characters containing or adjacent to
/// `char_col`. Non-identifier characters (including multi-byte UTF-8 like `→`
/// or `₹`) act as token boundaries.
///
/// All character access is bounds-checked so malformed input (empty line,
/// out-of-range column, multi-byte UTF-8) can never panic.
pub(crate) fn current_token_in_line(line: &str, char_col: usize) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut col = char_col.min(chars.len());
    while col > 0 {
        match chars.get(col - 1) {
            Some(ch) if ch.is_alphanumeric() || *ch == '_' => col -= 1,
            _ => break,
        }
    }
    let mut end = col;
    while end < chars.len() {
        match chars.get(end) {
            Some(ch) if ch.is_alphanumeric() || *ch == '_' => end += 1,
            _ => break,
        }
    }
    chars[col..end].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_token_in_line_empty_line_never_panics() {
        assert_eq!(current_token_in_line("", 0), "");
        assert_eq!(current_token_in_line("", 5), "");
    }

    #[test]
    fn current_token_in_line_out_of_range_col_clamps() {
        // Column past end of line clamps to line length (no panic).
        assert_eq!(current_token_in_line("hi", 100), "hi");
        assert_eq!(current_token_in_line("hello world", 999), "world");
    }

    #[test]
    fn current_token_in_line_multibyte_boundary_safe() {
        // Multi-byte UTF-8 must not panic on char-boundary slicing.
        assert_eq!(current_token_in_line("café", 4), "café");
        assert_eq!(current_token_in_line("a🙂b", 1), "a");
        assert_eq!(current_token_in_line("a🙂b", 3), "b");
    }

    #[test]
    fn current_token_in_line_identifier_extraction() {
        assert_eq!(current_token_in_line("using namespace std", 18), "std");
        assert_eq!(current_token_in_line("foo-bar", 3), "foo");
        assert_eq!(current_token_in_line("foo_bar", 7), "foo_bar");
        assert_eq!(current_token_in_line("foo-bar", 0), "foo");
    }
}
