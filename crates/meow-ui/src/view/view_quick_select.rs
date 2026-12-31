//! Ctrl+D quick-select: select the word under the cursor into Find &
//! Replace, then jump to subsequent occurrences on repeated presses.
//!
//! Normal mode keeps Neovim half-page-down parity (the vim engine handles
//! `Ctrl+D` there); Insert and Visual mode use quick-select.

use crate::view::EditorView;
use gpui::Context;
use meow_core::{Mode, Selection};

impl EditorView {
    /// Quick-select the word under the cursor (Ctrl+D) into Find & Replace,
    /// then jump to subsequent occurrences on repeated presses.
    ///
    /// - If Find & Replace is NOT open (or its query is empty): extract the
    ///   identifier word under the cursor, open Find & Replace with `query =
    ///   word` (case-sensitive), re-compute matches, and select the current
    ///   occurrence.
    /// - If Find & Replace IS open with a non-empty query: advance to the next
    ///   match (wrapping around), move the cursor there, and scroll it into
    ///   view.
    pub(crate) fn quick_select_next_occurrence(&mut self, cx: &mut Context<Self>) {
        // Find & Replace already open with a query: advance to next match.
        if self.find_replace_open && !self.find_replace.query.is_empty() {
            self.find_replace.next_match();
            if let Some(active) = self.find_replace.active_match() {
                let line = active.start.line;
                self.session.selection = Selection::new(active.start, active.end);
                if let Some(b) = self.session.workspace.active_buffer_mut() {
                    b.set_cursor_position(active.end);
                }
                self.sync_scroll(line);
            }
            cx.notify();
            return;
        }

        // Otherwise select the word under the cursor and open Find & Replace.
        let Some(buf) = self.session.workspace.active_buffer() else {
            return;
        };
        let pos = buf.cursor_position();
        let line_str = buf.line_str(pos.line).unwrap_or_default();
        let Some((_start, _end, word)) = word_under_cursor(&line_str, pos.col) else {
            return;
        };

        self.find_replace_open = true;
        self.find_replace.query = word;
        self.find_replace.case_sensitive = true;
        self.find_replace.use_regex = false;
        if let Some(b) = self.session.workspace.active_buffer() {
            self.find_replace.find_all(b);
        }

        if let Some(active) = self.find_replace.active_match() {
            let line = active.start.line;
            self.session.selection = Selection::new(active.start, active.end);
            if let Some(b) = self.session.workspace.active_buffer_mut() {
                b.set_cursor_position(active.end);
            }
            self.sync_scroll(line);
        }
        self.session.vim.mode = Mode::Visual;
        cx.notify();
    }
}

/// Extract the identifier word under `col` in `line`.
///
/// Returns `(start_col, end_col_exclusive, word)` when the character at `col`
/// is an ASCII identifier character (`[A-Za-z0-9_]`), otherwise `None`.
pub(crate) fn word_under_cursor(line: &str, col: usize) -> Option<(usize, usize, String)> {
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() || col >= chars.len() {
        return None;
    }
    let c = chars[col];
    if !(c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let mut start = col;
    while start > 0
        && (chars[start.saturating_sub(1)].is_ascii_alphanumeric()
            || chars[start.saturating_sub(1)] == '_')
    {
        start -= 1;
    }
    let mut end = col;
    while end < chars.len() && (chars[end].is_ascii_alphanumeric() || chars[end] == '_') {
        end += 1;
    }
    let word: String = chars[start..end].iter().collect();
    Some((start, end, word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_under_cursor_ascii_identifier() {
        assert_eq!(
            word_under_cursor("fn main() {}", 1),
            Some((0, 2, "fn".to_string()))
        );
        assert_eq!(
            word_under_cursor("let foo_bar = 1;", 7),
            Some((4, 11, "foo_bar".to_string()))
        );
        assert_eq!(
            word_under_cursor("hello_world42", 5),
            Some((0, 13, "hello_world42".to_string()))
        );
    }

    #[test]
    fn word_under_cursor_punctuation_boundaries() {
        assert_eq!(word_under_cursor("a+b", 1), None); // '+' is not an identifier char
        assert_eq!(word_under_cursor("a.b", 1), None); // '.' splits identifiers
        assert_eq!(word_under_cursor("foo-bar", 3), None); // '-'
        assert_eq!(word_under_cursor("  ", 0), None); // space
    }

    #[test]
    fn word_under_cursor_utf8_line() {
        // 'é' at col 1 is not an ASCII identifier char -> None.
        assert_eq!(word_under_cursor("héllo", 1), None);
        // ASCII word detection works around multi-byte UTF-8 chars.
        assert_eq!(
            word_under_cursor("héllo", 2),
            Some((2, 5, "llo".to_string()))
        );
    }

    #[test]
    fn word_under_cursor_empty_line() {
        assert_eq!(word_under_cursor("", 0), None);
        assert_eq!(word_under_cursor("", 5), None);
    }

    #[test]
    fn word_under_cursor_col_past_end() {
        assert_eq!(word_under_cursor("foo", 10), None);
        assert_eq!(word_under_cursor("foo", 3), None); // col == len
    }
}
