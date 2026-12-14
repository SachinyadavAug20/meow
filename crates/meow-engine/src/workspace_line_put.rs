use crate::vim::VimEngine;
use crate::workspace::Workspace;
use meow_core::Position;

/// Column of the first non-whitespace character of `s`, or `s.len()` if blank.
fn first_non_blank(s: &str) -> usize {
    s.chars()
        .position(|c| !c.is_whitespace())
        .unwrap_or(s.len())
}

/// `p` / `P`: put register text with exact linewise / charwise semantics.
pub(crate) fn apply_put(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
    after: bool,
) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let (text, linewise) = vim.paste_register();
    if text.is_empty() {
        return Some(buf.cursor_position());
    }

    if linewise {
        // Paste whole line(s) below (`p`) or above (`P`) the current line.
        // `text` is the yanked line(s) without a trailing newline.
        let (insert_pos, target_line, surround) = if after {
            // `p`: put below — append at the inclusive end of the current line.
            let line_len = buf.line_len(pos.line).unwrap_or(0);
            (
                Position {
                    line: pos.line,
                    col: line_len,
                },
                pos.line + 1,
                ("\n".to_string(), String::new()),
            )
        } else {
            // `P`: put above — insert at the start of the current line.
            (
                Position {
                    line: pos.line,
                    col: 0,
                },
                pos.line,
                (String::new(), "\n".to_string()),
            )
        };
        let (pre, post) = surround;
        buf.insert_str(insert_pos, &(pre + &text + &post));
        let inserted_line = buf.line_str(target_line).unwrap_or_default();
        let fnb = first_non_blank(&inserted_line);
        buf.set_cursor_position(Position {
            line: target_line,
            col: fnb,
        });
    } else {
        let line_len = buf.line_len(pos.line).unwrap_or(0);
        let insert_col = if after {
            if pos.col < line_len {
                pos.col + 1
            } else {
                line_len
            }
        } else {
            pos.col
        };
        buf.insert_str(
            Position {
                line: pos.line,
                col: insert_col,
            },
            &text,
        );
        let inserted_chars = text.chars().count();
        let last_char_col = insert_col.saturating_add(inserted_chars).saturating_sub(1);
        buf.set_cursor_position(Position {
            line: pos.line,
            col: last_char_col,
        });
    }
    Some(buf.cursor_position())
}

/// `x` / `X`: delete the character under / before the cursor, yanking it
/// charwise into the unnamed register, then clamp the cursor to EOL.
pub(crate) fn apply_delete_char(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
    after: bool,
) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line_len = buf.line_len(pos.line).unwrap_or(0);
    let (char_idx, col) = if after {
        if pos.col >= line_len {
            return Some(buf.cursor_position());
        }
        (buf.pos_to_char(pos), pos.col)
    } else {
        if pos.col == 0 {
            return Some(buf.cursor_position());
        }
        (
            buf.pos_to_char(Position {
                line: pos.line,
                col: pos.col.saturating_sub(1),
            }),
            pos.col.saturating_sub(1),
        )
    };
    let line_str = buf.line_str(pos.line).unwrap_or_default();
    let removed: String = line_str.chars().skip(col).take(1).collect();
    let reg_name = vim.pending_register.take();
    vim.store_register(reg_name, removed, false);
    buf.delete_range(char_idx, char_idx + 1);
    let new_col = if after {
        pos.col.min(line_len.saturating_sub(1))
    } else {
        pos.col.saturating_sub(1)
    };
    buf.set_cursor_position(Position {
        line: pos.line,
        col: new_col,
    });
    Some(buf.cursor_position())
}

/// `%`: jump to the matching bracket.
pub(crate) fn apply_match_bracket(workspace: &mut Workspace) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line = pos.line;
    let line_str = buf.line_str(line).unwrap_or_default();
    let chars: Vec<char> = line_str.chars().collect();
    let n = chars.len();
    let col = pos.col.min(n);

    fn is_opener(c: char) -> bool {
        matches!(c, '(' | '[' | '{' | '<')
    }
    fn is_closer(c: char) -> bool {
        matches!(c, ')' | ']' | '}' | '>')
    }
    fn match_of(c: char) -> Option<char> {
        match c {
            '(' => Some(')'),
            '[' => Some(']'),
            '{' => Some('}'),
            '<' => Some('>'),
            ')' => Some('('),
            ']' => Some('['),
            '}' => Some('{'),
            '>' => Some('<'),
            _ => None,
        }
    }

    // Determine the starting bracket: the one under the cursor, or the first
    // bracket scanning forward on the current line.
    let (start_col, start_char) = if col < n && (is_opener(chars[col]) || is_closer(chars[col])) {
        (col, chars[col])
    } else {
        let idx = chars.iter().position(|c| is_opener(*c) || is_closer(*c))?;
        (idx, chars[idx])
    };

    let target = match_of(start_char)?;
    let forward = is_opener(start_char);

    let mut found = None;
    if forward {
        let mut depth = 1isize;
        let mut i = start_col + 1;
        while i < n {
            if chars[i] == start_char {
                depth += 1;
            } else if chars[i] == target {
                depth -= 1;
                if depth == 0 {
                    found = Some(i);
                    break;
                }
            }
            i += 1;
        }
    } else {
        let mut depth = 1isize;
        let mut i = start_col.saturating_sub(1);
        loop {
            if i >= n || i >= start_col {
                break;
            }
            if chars[i] == start_char {
                depth += 1;
            } else if chars[i] == target {
                depth -= 1;
                if depth == 0 {
                    found = Some(i);
                    break;
                }
            }
            if i == 0 {
                break;
            }
            i -= 1;
        }
    }

    let match_col = found?;
    buf.set_cursor_position(Position {
        line,
        col: match_col,
    });
    Some(buf.cursor_position())
}

/// `~`: toggle case of the character under the cursor, advance right one.
pub(crate) fn apply_toggle_case(workspace: &mut Workspace) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line_len = buf.line_len(pos.line).unwrap_or(0);
    if pos.col >= line_len {
        return Some(buf.cursor_position());
    }
    let char_idx = buf.pos_to_char(pos);
    let line_str = buf.line_str(pos.line).unwrap_or_default();
    let ch: char = line_str.chars().nth(pos.col).unwrap_or('\0');
    let toggled = if ch.is_lowercase() {
        ch.to_uppercase().to_string()
    } else if ch.is_uppercase() {
        ch.to_lowercase().to_string()
    } else {
        ch.to_string()
    };
    buf.replace_range(char_idx, char_idx + 1, &toggled);
    let new_col = (pos.col + 1).min(line_len);
    buf.set_cursor_position(Position {
        line: pos.line,
        col: new_col,
    });
    Some(buf.cursor_position())
}
