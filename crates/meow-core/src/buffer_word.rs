use crate::{Buffer, Position};

/// Move to the start of the next word from `pos`. When `big` is true, uses
/// whitespace-delimited WORDs; otherwise uses keyword/punctuation words.
pub(crate) fn word_forward(buf: &Buffer, pos: Position, big: bool) -> Position {
    if let Some((line, col)) = crate::buffer_word::next_word_start(buf, pos.line, pos.col, big) {
        Position { line, col }
    } else {
        // No further word: go to the end of the current line (inclusive EOL),
        // matching historical behavior for a final/only word.
        let line_len = buf.line_len(pos.line).unwrap_or(0);
        Position {
            line: pos.line,
            col: line_len,
        }
    }
}

/// Move to the start of the previous word from `pos`. When `big` is true, uses
/// whitespace-delimited WORDs; otherwise uses keyword/punctuation words.
pub(crate) fn word_backward(buf: &Buffer, pos: Position, big: bool) -> Position {
    if let Some((line, col)) = crate::buffer_word::prev_word_start(buf, pos.line, pos.col, big) {
        Position { line, col }
    } else {
        Position::origin()
    }
}

/// Move to the end of the current word from `pos`. When `big` is true, uses
/// WORDs; otherwise keyword/punctuation words.
pub(crate) fn word_end(buf: &Buffer, pos: Position, big: bool) -> Position {
    let line_count = buf.line_count();
    let mut line = pos.line;
    let mut col = pos.col;
    loop {
        if line >= line_count {
            return pos;
        }
        let line_str = buf.line_str(line).unwrap_or_default();
        let chars: Vec<char> = line_str.chars().collect();
        let n = chars.len();
        if col >= n {
            if line + 1 < line_count {
                line += 1;
                col = 0;
                continue;
            }
            return Position {
                line: line_count - 1,
                col: n.saturating_sub(1),
            };
        }
        if col == 0 && n > 0 && chars[0].is_whitespace() {
            col = skip_spaces(&line_str, 0);
            if col >= n {
                if line + 1 < line_count {
                    line += 1;
                    col = 0;
                    continue;
                }
                return Position {
                    line: line_count - 1,
                    col: n.saturating_sub(1),
                };
            }
        }
        let end = word_end_index(&chars, col, big);
        if end > col {
            return Position {
                line,
                col: end.saturating_sub(1),
            };
        }
        // No word at `col` (shouldn't happen after skipping spaces); advance.
        if line + 1 < line_count {
            line += 1;
            col = 0;
            continue;
        }
        return Position {
            line: line_count - 1,
            col: n.saturating_sub(1),
        };
    }
}

/// Column of the first non-whitespace character of `s`, or `s.len()` if blank.
pub(crate) fn first_non_blank_col(s: &str) -> usize {
    s.chars()
        .position(|c| !c.is_whitespace())
        .unwrap_or(s.len())
}

/// Column of the last non-whitespace character of `s`, or `0` if blank.
pub(crate) fn last_non_blank_col(s: &str) -> usize {
    let chars: Vec<char> = s.chars().collect();
    let mut i = chars.len();
    while i > 0 {
        i -= 1;
        if !chars[i].is_whitespace() {
            return i;
        }
    }
    0
}

/// `true` for keyword characters (letters, digits, underscore).
fn is_keyword_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Index of the first non-space at or after `i`, or `n` if none.
fn skip_spaces(s: &str, mut i: usize) -> usize {
    let n = s.len();
    let chars: Vec<char> = s.chars().collect();
    while i < n && chars[i].is_whitespace() {
        i += 1;
    }
    i
}

/// End (exclusive) of the word starting at `i`. For `big=false`, a word is a
/// maximal keyword run or a single punctuation character; for `big=true`, a
/// WORD is a maximal non-whitespace run.
fn word_end_index(chars: &[char], i: usize, big: bool) -> usize {
    let n = chars.len();
    let c = chars[i];
    if big {
        let mut j = i;
        while j < n && !chars[j].is_whitespace() {
            j += 1;
        }
        j
    } else if is_keyword_char(c) {
        let mut j = i;
        while j < n && is_keyword_char(chars[j]) {
            j += 1;
        }
        j
    } else {
        i + 1 // a single punctuation character is its own word
    }
}

/// Start of the next word at or after `(line, col)`, crossing line breaks.
/// Starting position is advanced past the current word/whitespace run first,
/// so `w` from the start of a word lands on the following word.
/// Returns `None` if there is no further word in the buffer.
pub(crate) fn next_word_start(
    buf: &Buffer,
    mut line: usize,
    mut col: usize,
    big: bool,
) -> Option<(usize, usize)> {
    let line_count = buf.line_count();
    while line < line_count {
        let line_str = buf.line_str(line).unwrap_or_default();
        let chars: Vec<char> = line_str.chars().collect();
        let n = chars.len();
        if col >= n {
            line += 1;
            col = 0;
            continue;
        }
        if chars[col].is_whitespace() {
            // Skip the whitespace run; the next non-space is a word start.
            while col < n && chars[col].is_whitespace() {
                col += 1;
            }
            if col < n {
                return Some((line, col));
            }
            line += 1;
            col = 0;
            continue;
        }
        // On a word: skip it, then any trailing whitespace, to find the next.
        let end = word_end_index(&chars, col, big);
        col = end;
        while col < n && chars[col].is_whitespace() {
            col += 1;
        }
        if col < n {
            return Some((line, col));
        }
        line += 1;
        col = 0;
    }
    None
}

/// Start of the previous word at or before `(line, col)`, crossing line breaks.
/// Returns `None` if there is no earlier word in the buffer.
pub(crate) fn prev_word_start(
    buf: &Buffer,
    mut line: usize,
    mut col: usize,
    big: bool,
) -> Option<(usize, usize)> {
    while line < buf.line_count() {
        let line_str = buf.line_str(line).unwrap_or_default();
        let chars: Vec<char> = line_str.chars().collect();
        if col == 0 {
            if line == 0 {
                return None;
            }
            line -= 1;
            col = buf.line_str(line).unwrap_or_default().chars().count();
            continue;
        }
        col -= 1;
        while col > 0 && chars[col].is_whitespace() {
            col -= 1;
        }
        if col == 0 && chars[0].is_whitespace() {
            if line == 0 {
                return None;
            }
            line -= 1;
            col = buf.line_str(line).unwrap_or_default().chars().count();
            continue;
        }
        let c = chars[col];
        let mut start = col;
        if big {
            while start > 0 && !chars[start - 1].is_whitespace() {
                start -= 1;
            }
        } else if is_keyword_char(c) {
            while start > 0 && is_keyword_char(chars[start - 1]) {
                start -= 1;
            }
        }
        return Some((line, start));
    }
    None
}
