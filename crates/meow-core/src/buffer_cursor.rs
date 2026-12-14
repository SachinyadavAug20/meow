use crate::{Buffer, MoveDirection, Position};
/// Returns `true` for characters that make up a "word" (vim word motion).
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Move to the start of the next word from `pos`.
fn word_forward(buf: &Buffer, pos: Position) -> Position {
    let line_count = buf.line_count();
    let mut line = pos.line;
    let mut col = pos.col;
    loop {
        let line_str = buf.line_str(line).unwrap_or_default();
        let chars: Vec<char> = line_str.chars().collect();
        if col >= chars.len() {
            if line < line_count - 1 {
                line += 1;
                col = 0;
                continue;
            }
            return pos;
        }
        if is_word_char(chars[col]) {
            while col < chars.len() && is_word_char(chars[col]) {
                col += 1;
            }
            while col < chars.len() && !is_word_char(chars[col]) {
                col += 1;
            }
            if col < chars.len() {
                return Position { line, col };
            }
            if line < line_count - 1 {
                line += 1;
                col = 0;
                continue;
            }
            return Position {
                line,
                col: chars.len(),
            };
        } else {
            while col < chars.len() && !is_word_char(chars[col]) {
                col += 1;
            }
            if col < chars.len() {
                return Position { line, col };
            }
            if line < line_count - 1 {
                line += 1;
                col = 0;
                continue;
            }
            return Position {
                line,
                col: chars.len(),
            };
        }
    }
}

fn word_backward(buf: &Buffer, pos: Position) -> Position {
    let mut line = pos.line;
    let mut col = pos.col.saturating_sub(1);
    loop {
        if col == 0 && line == 0 {
            return Position::origin();
        }
        let line_str = buf.line_str(line).unwrap_or_default();
        let chars: Vec<char> = line_str.chars().collect();
        if col >= chars.len() {
            col = chars.len().saturating_sub(1);
        }
        // Skip non-word chars going backward.
        while col > 0 && !is_word_char(chars[col]) {
            col -= 1;
        }
        // Skip word chars going backward to find the start.
        let mut start = col;
        while start > 0 && is_word_char(chars[start.saturating_sub(1)]) {
            start -= 1;
        }
        // If start < col we found a word; if start==col and it's a word char, start is the word.
        if start < col || (start == col && col < chars.len() && is_word_char(chars[col])) {
            return Position { line, col: start };
        }
        // Move to end of previous line.
        if line > 0 {
            line -= 1;
            let prev = buf.line_str(line).unwrap_or_default();
            col = prev.chars().count();
            continue;
        }
        return Position::origin();
    }
}

fn word_end(buf: &Buffer, pos: Position) -> Position {
    let line_count = buf.line_count();
    let mut line = pos.line;
    let mut col = pos.col;
    loop {
        let line_str = buf.line_str(line).unwrap_or_default();
        let chars: Vec<char> = line_str.chars().collect();
        if col < chars.len() && is_word_char(chars[col]) {
            let mut end = col;
            while end < chars.len() && is_word_char(chars[end]) {
                end += 1;
            }
            return Position {
                line,
                col: end.saturating_sub(1),
            };
        }
        // Move past non-word chars on this line.
        while col < chars.len() && !is_word_char(chars[col]) {
            col += 1;
        }
        if col < chars.len() {
            // Now on a word char; its end is the word end.
            let mut end = col;
            while end < chars.len() && is_word_char(chars[end]) {
                end += 1;
            }
            return Position {
                line,
                col: end.saturating_sub(1),
            };
        }
        if line < line_count - 1 {
            line += 1;
            col = 0;
            continue;
        }
        return pos;
    }
}

pub fn move_cursor(buf: &Buffer, pos: Position, direction: MoveDirection) -> Position {
    let line_count = buf.line_count();
    if line_count == 0 {
        return pos;
    }
    match direction {
        MoveDirection::Left => {
            if pos.col > 0 {
                Position {
                    line: pos.line,
                    col: pos.col - 1,
                }
            } else if pos.line > 0 {
                let prev_line = pos.line - 1;
                let prev_len = buf.line_len(prev_line).unwrap_or(0);
                Position {
                    line: prev_line,
                    col: prev_len,
                }
            } else {
                pos
            }
        }
        MoveDirection::Right => {
            let line_len = buf.line_len(pos.line).unwrap_or(0);
            if pos.col < line_len {
                Position {
                    line: pos.line,
                    col: pos.col + 1,
                }
            } else if pos.line < line_count - 1 {
                Position {
                    line: pos.line + 1,
                    col: 0,
                }
            } else {
                pos
            }
        }
        MoveDirection::RightInclusive => {
            let line_len = buf.line_len(pos.line).unwrap_or(0);
            if pos.col < line_len {
                Position {
                    line: pos.line,
                    col: pos.col + 1,
                }
            } else if pos.line < line_count - 1 {
                Position {
                    line: pos.line + 1,
                    col: 0,
                }
            } else {
                pos
            }
        }
        MoveDirection::Up => {
            if pos.line > 0 {
                let new_line = pos.line - 1;
                let new_line_len = buf.line_len(new_line).unwrap_or(0);
                let col = pos.col.min(new_line_len);
                Position {
                    line: new_line,
                    col,
                }
            } else {
                pos
            }
        }
        MoveDirection::Down => {
            if pos.line < line_count - 1 {
                let new_line = pos.line + 1;
                let new_line_len = buf.line_len(new_line).unwrap_or(0);
                let col = pos.col.min(new_line_len);
                Position {
                    line: new_line,
                    col,
                }
            } else {
                pos
            }
        }
        MoveDirection::LineStart => Position {
            line: pos.line,
            col: 0,
        },
        MoveDirection::LineEnd => {
            let line_len = buf.line_len(pos.line).unwrap_or(0);
            Position {
                line: pos.line,
                col: line_len,
            }
        }
        MoveDirection::DocumentStart => Position::origin(),
        MoveDirection::DocumentEnd => {
            let last_line = line_count - 1;
            let last_len = buf.line_len(last_line).unwrap_or(0);
            Position {
                line: last_line,
                col: last_len,
            }
        }
        MoveDirection::WordForward => word_forward(buf, pos),
        MoveDirection::WordBackward => word_backward(buf, pos),
        MoveDirection::WordEnd => word_end(buf, pos),
        MoveDirection::PageUp => Position {
            line: pos.line.saturating_sub(10),
            col: pos.col,
        },
        MoveDirection::PageDown => Position {
            line: pos.line + 10,
            col: pos.col,
        },
        MoveDirection::HalfPageUp => Position {
            line: pos.line.saturating_sub(5),
            col: pos.col,
        },
        MoveDirection::HalfPageDown => Position {
            line: pos.line + 5,
            col: pos.col,
        },
    }
}

/// Returns the title (file name) of `buf`.
pub fn title(buf: &Buffer) -> &str {
    buf.path
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("scratch")
}

/// Returns the number of lines in `buf`.
pub fn line_count(buf: &Buffer) -> usize {
    buf.rope.len_lines()
}

/// Returns the text of `line`, with trailing `'\r'` and `'\n'` stripped so it
/// never contains line endings.
pub fn line_str(buf: &Buffer, line: usize) -> Option<String> {
    if line < buf.line_count() {
        Some(
            buf.rope
                .line(line)
                .to_string()
                .trim_end_matches(['\r', '\n'])
                .to_string(),
        )
    } else {
        None
    }
}

pub fn line_len(buf: &Buffer, line: usize) -> Option<usize> {
    if line < buf.line_count() {
        let line_str = buf.rope.line(line).to_string();
        let sanitized = line_str.trim_end_matches(['\r', '\n']);
        Some(sanitized.chars().count())
    } else {
        None
    }
}
