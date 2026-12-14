use crate::buffer_word::{
    first_non_blank_col, last_non_blank_col, word_backward, word_end, word_forward,
};
use crate::{Buffer, MoveDirection, Position};

/// Move `pos` one step in `direction`, clamping to document bounds.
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
        MoveDirection::WordForward => word_forward(buf, pos, false),
        MoveDirection::WordBackward => word_backward(buf, pos, false),
        MoveDirection::WordEnd => word_end(buf, pos, false),
        MoveDirection::WordForwardBig => word_forward(buf, pos, true),
        MoveDirection::WordBackwardBig => word_backward(buf, pos, true),
        MoveDirection::WordEndBig => word_end(buf, pos, true),
        MoveDirection::FirstNonBlank => {
            let line_str = buf.line_str(pos.line).unwrap_or_default();
            let col = first_non_blank_col(&line_str);
            Position {
                line: pos.line,
                col,
            }
        }
        MoveDirection::LastNonBlank => {
            let line_str = buf.line_str(pos.line).unwrap_or_default();
            let col = last_non_blank_col(&line_str);
            Position {
                line: pos.line,
                col,
            }
        }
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
        MoveDirection::ParagraphBackward => {
            // Go to the start of the current paragraph (first line after an
            // empty line, or the first line of the document).
            let mut line = pos.line;
            while line > 0 {
                let prev = buf.line_str(line - 1).unwrap_or_default();
                if prev.trim().is_empty() {
                    break;
                }
                line -= 1;
            }
            let line_str = buf.line_str(line).unwrap_or_default();
            let col = first_non_blank_col(&line_str);
            Position { line, col }
        }
        MoveDirection::ParagraphForward => {
            // Go to the end of the current paragraph (last non-empty line
            // before an empty line, or the last line of the document).
            let line_count = buf.line_count();
            let mut line = pos.line;
            while line + 1 < line_count {
                let next = buf.line_str(line + 1).unwrap_or_default();
                if next.trim().is_empty() {
                    break;
                }
                line += 1;
            }
            let line_str = buf.line_str(line).unwrap_or_default();
            let col = last_non_blank_col(&line_str);
            Position { line, col }
        }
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

/// Returns the character length of `line` (excluding trailing newline / carriage return).
pub fn line_len(buf: &Buffer, line: usize) -> Option<usize> {
    if line < buf.line_count() {
        let line_str = buf.rope.line(line).to_string();
        let sanitized = line_str.trim_end_matches(['\r', '\n']);
        Some(sanitized.chars().count())
    } else {
        None
    }
}
