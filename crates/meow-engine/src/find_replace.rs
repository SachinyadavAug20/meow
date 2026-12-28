//! Editor find & replace state machine — pure Rust, zero GUI.
//!
//! `FindReplaceState` holds the query, replacement, flags, match list, and
//! active index. `find_all` scans the buffer; `next_match`/`prev_match` move
//! the active match; `replace_current` replaces one match; `replace_all`
//! replaces every match inside a single undo transaction (so `u` in Vim
//! Normal mode undoes the entire "Replace All" in one step).
//!
//! Pure `std` + `regex`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use meow_core::{Buffer, Position};
use regex::RegexBuilder;

/// A single match span within the buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchSpan {
    /// Start of the match (inclusive).
    pub start: Position,
    /// End of the match (exclusive).
    pub end: Position,
    /// The matched text.
    pub text: String,
}

/// State for find & replace.
#[derive(Debug, Clone)]
pub struct FindReplaceState {
    /// Search query.
    pub query: String,
    /// Replacement text.
    pub replacement: String,
    /// Case-sensitive match.
    pub case_sensitive: bool,
    /// Treat query as a regular expression.
    pub use_regex: bool,
    /// Match only whole words (bounded by non-word characters or string ends).
    pub whole_word: bool,
    /// All matches in the buffer (sorted by position).
    pub matches: Vec<MatchSpan>,
    /// Index of the currently active match, if any.
    pub active_index: Option<usize>,
}

impl Default for FindReplaceState {
    fn default() -> Self {
        Self::new()
    }
}

impl FindReplaceState {
    /// Create an empty find & replace state.
    pub fn new() -> Self {
        Self {
            query: String::new(),
            replacement: String::new(),
            case_sensitive: false,
            use_regex: false,
            whole_word: false,
            matches: Vec::new(),
            active_index: None,
        }
    }

    /// Number of matches found.
    pub fn match_count(&self) -> usize {
        self.matches.len()
    }

    /// Whether the active match is set.
    pub const fn has_active(&self) -> bool {
        self.active_index.is_some()
    }

    /// Search the entire buffer for matches and record them.
    ///
    /// Returns the number of matches found. Sets `active_index` to `0` if at
    /// least one match exists, otherwise `None`.
    pub fn find_all(&mut self, buffer: &Buffer) -> usize {
        self.matches.clear();
        self.active_index = None;

        if self.query.is_empty() {
            return 0;
        }

        let line_count = buffer.line_count();
        for line_idx in 0..line_count {
            let line = match buffer.line_str(line_idx) {
                Some(l) => l,
                None => continue,
            };
            let matches_on_line = self.find_in_line(&line);
            for (byte_start, byte_end, text) in matches_on_line {
                // Convert byte offsets to char columns for Position.
                let col_start = line[..byte_start].chars().count();
                let col_end = line[..byte_end].chars().count();
                self.matches.push(MatchSpan {
                    start: Position::new(line_idx, col_start),
                    end: Position::new(line_idx, col_end),
                    text,
                });
            }
        }

        if !self.matches.is_empty() {
            self.active_index = Some(0);
        }
        self.matches.len()
    }

    /// Find all matches within a single line.
    ///
    /// Returns byte offsets (start, end) and matched text. Byte offsets are
    /// converted to char columns by callers via `line[..b].chars().count()`.
    fn find_in_line(&self, line: &str) -> Vec<(usize, usize, String)> {
        let mut out = Vec::new();

        if self.use_regex {
            match RegexBuilder::new(&self.query)
                .case_insensitive(!self.case_sensitive)
                .build()
            {
                Ok(re) => {
                    for mat in re.find_iter(line) {
                        out.push((mat.start(), mat.end(), mat.as_str().to_string()));
                    }
                }
                Err(_) => return out,
            }
        } else {
            // Use regex with escaped query for literal search, supporting
            // case-insensitive matching without to_lowercase() byte-length
            // changes that would panic on Unicode (İ, ß, Σ, etc.).
            let pattern = regex::escape(&self.query);
            match RegexBuilder::new(&pattern)
                .case_insensitive(!self.case_sensitive)
                .build()
            {
                Ok(re) => {
                    for mat in re.find_iter(line) {
                        out.push((mat.start(), mat.end(), mat.as_str().to_string()));
                    }
                }
                Err(_) => return out,
            }
        }

        Self::filter_whole_word(line, out, self.whole_word)
    }

    /// Returns `true` if `c` is a word character (alphanumeric or underscore),
    /// used for whole-word boundary detection.
    fn is_word_char(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    /// Filter matches to whole words only when `whole_word` is set: a match is
    /// a whole word when the characters immediately before and after it (if
    /// any) are not word characters.
    fn filter_whole_word(
        line: &str,
        matches: Vec<(usize, usize, String)>,
        whole_word: bool,
    ) -> Vec<(usize, usize, String)> {
        if !whole_word {
            return matches;
        }
        matches
            .into_iter()
            .filter(|(start, end, _)| {
                let before_ok =
                    *start == 0 || !Self::is_word_char(line[..*start].chars().next_back().unwrap());
                let after_ok =
                    *end == line.len() || !Self::is_word_char(line[*end..].chars().next().unwrap());
                before_ok && after_ok
            })
            .collect()
    }

    /// Move the active index to the next match (wrapping around).
    pub fn next_match(&mut self) {
        if self.matches.is_empty() {
            return;
        }
        let n = self.matches.len();
        self.active_index = match self.active_index {
            Some(i) => Some((i + 1) % n),
            None => Some(0),
        };
    }

    /// Move the active index to the previous match (wrapping around).
    pub fn prev_match(&mut self) {
        if self.matches.is_empty() {
            return;
        }
        let n = self.matches.len();
        self.active_index = match self.active_index {
            Some(0) => Some(n - 1),
            Some(i) => Some(i - 1),
            None => Some(0),
        };
    }

    /// Return a reference to the currently active match, if any.
    pub fn active_match(&self) -> Option<&MatchSpan> {
        self.active_index.and_then(|i| self.matches.get(i))
    }

    /// Replace the currently active match with `replacement` in `buffer`.
    ///
    /// After replacement, re-runs `find_all` and adjusts `active_index` to
    /// point at the next match after the replaced region (or the last match
    /// if none follows). Returns the matched text that was replaced, if any.
    pub fn replace_current(&mut self, buffer: &mut Buffer) -> Option<String> {
        let span = {
            let s = self.active_match()?;
            s.clone()
        };

        let char_start = buffer.pos_to_char(span.start);
        let char_end = buffer.pos_to_char_inclusive(span.end);
        buffer.replace_range(char_start, char_end, &self.replacement);

        // Re-find and reposition the active index.
        let prev_active = self.active_index;
        self.find_all(buffer);
        if self.matches.is_empty() {
            self.active_index = None;
        } else {
            // Try to keep the active index near where it was.
            let target = prev_active.unwrap_or(0).min(self.matches.len() - 1);
            self.active_index = Some(target);
        }
        Some(span.text)
    }

    /// Replace every match in `buffer` with `replacement`, all inside a
    /// single undo transaction so `u` undoes the whole "Replace All" at once.
    ///
    /// Returns the number of replacements made.
    pub fn replace_all(&mut self, buffer: &mut Buffer) -> usize {
        if self.matches.is_empty() {
            return 0;
        }

        buffer.begin_transaction();

        // Build the new content by walking matches left-to-right, copying
        // unmatched regions verbatim and substituting the replacement for each
        // match. This avoids position-shifting issues from multiple edits.
        let mut new_content = String::new();
        let mut prev_end = 0usize;
        let mut count = 0usize;

        // Matches are sorted by position; iterate left to right.
        for span in &self.matches {
            let start = buffer.pos_to_char(span.start);
            // end is exclusive; use inclusive conversion so the final match's
            // end column (== line_len) isn't clamped down by one.
            let end = buffer.pos_to_char_inclusive(span.end);
            // Copy the unmatched text before this match.
            let before = buffer
                .rope
                .get_slice(prev_end..start)
                .map_or(String::new(), |s| s.to_string());
            new_content.push_str(&before);
            new_content.push_str(&self.replacement);
            prev_end = end;
            count += 1;
        }
        // Copy the remaining tail after the last match.
        let tail = buffer
            .rope
            .get_slice(prev_end..)
            .map_or(String::new(), |s| s.to_string());
        new_content.push_str(&tail);

        // Replace the entire buffer content in one operation.
        let total_len = buffer.rope.len_chars();
        buffer.replace_range(0, total_len, &new_content);

        buffer.commit_transaction();

        // Re-find after the bulk replacement.
        self.find_all(buffer);
        count
    }
}
