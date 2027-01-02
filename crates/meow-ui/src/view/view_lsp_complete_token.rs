//! Token extraction helpers for LSP completion.
//!
//! Extracted from `view_lsp_complete.rs` to stay under the LOC cap.

/// Current identifier token under `start_col` (char column) of `line_text`.
pub(crate) fn current_token(line_text: &str, start_col: usize) -> String {
    let chars: Vec<char> = line_text.chars().collect();
    let mut col = start_col.min(chars.len());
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

/// Character column where the identifier under `char_col` starts.
pub(crate) fn current_token_start(line_text: &str, char_col: usize) -> usize {
    let chars: Vec<char> = line_text.chars().collect();
    let mut col = char_col.min(chars.len());
    while col > 0 {
        match chars.get(col - 1) {
            Some(ch) if ch.is_alphanumeric() || *ch == '_' => col -= 1,
            _ => break,
        }
    }
    col
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_token_start_finds_word_start() {
        // "using namespace st" — cursor at col 18 (end of "st"), token starts at 16.
        assert_eq!(current_token_start("using namespace st", 18), 16);
        // Cursor at col 16 (start of "st") → start is 16.
        assert_eq!(current_token_start("using namespace st", 16), 16);
        // Cursor at col 0 → start is 0.
        assert_eq!(current_token_start("using namespace st", 0), 0);
        // Non-identifier char before cursor → start is cursor col.
        assert_eq!(current_token_start("using namespace ", 16), 16);
        // Empty line → start is 0.
        assert_eq!(current_token_start("", 0), 0);
        // Underscore is part of identifier.
        assert_eq!(current_token_start("foo_bar", 7), 0);
    }

    #[test]
    fn current_token_start_clamps_to_line_length() {
        // Cursor past end of line clamps to line length.
        assert_eq!(current_token_start("hi", 100), 0);
    }

    #[test]
    fn current_token_extracts_identifier() {
        let cases = [
            ("using namespace std", 18, "std"),
            ("using namespace std", 0, "using"),
            ("using namespace std", 7, "namespace"),
            ("using namespace std", 100, "std"),
            ("", 0, ""),
            ("foo-bar", 3, "foo"),
            ("foo-bar", 4, "bar"),
            ("foo_bar", 7, "foo_bar"),
        ];
        for (line, col, expected) in cases {
            assert_eq!(current_token(line, col), expected);
        }
    }
}
