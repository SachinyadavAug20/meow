use crate::vim::{VimEngine, text_objects};
use crate::workspace::Workspace;
use crate::workspace_edits::apply_linewise_delete;
use crate::workspace_number::{comment_prefix, substitute_line};
use meow_core::{Mode, MoveDirection, Position};

/// Apply a delete/yank/change motion command. `kind` distinguishes the
/// operation: 0=delete, 1=yank, 2=change.
pub(crate) fn apply_motion_cmd(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
    kind: u8,
    dir: MoveDirection,
    count: usize,
) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let start_pos = buf.cursor_position();
    let mut pos = start_pos;
    for _ in 0..count {
        pos = buf.move_cursor(pos, dir);
    }
    let linewise = matches!(dir, MoveDirection::Up | MoveDirection::Down)
        || (kind != 0 && dir == MoveDirection::LineEnd);
    if linewise && kind == 0 {
        if pos.line == start_pos.line {
            // Motion didn't advance (at a document edge, e.g. `dj` on the last
            // line or `dk` on the first): delete the current line linewise
            // instead of deleting nothing. The `buf` borrow ends here so
            // `apply_linewise_delete` can re-borrow the workspace.
            return apply_linewise_delete(workspace, vim, start_pos.line, 1);
        }
        pos = Position {
            line: pos.line.saturating_add(1),
            col: 0,
        };
    }
    let start_char = buf.pos_to_char(start_pos);
    let mut end_char = buf.pos_to_char_inclusive(pos);
    let text = buf.text_between(start_pos, pos);
    if dir == MoveDirection::WordEnd {
        end_char = end_char.saturating_add(1);
    }
    if dir == MoveDirection::LineEnd {
        end_char = end_char.saturating_add(1);
    }
    if kind != 1 {
        buf.delete_range(start_char.min(end_char), start_char.max(end_char));
    }
    let reg_name = vim.pending_register.take();
    vim.store_register(reg_name, text, linewise || dir == MoveDirection::LineEnd);
    match kind {
        0 => {
            buf.set_cursor_position(start_pos);
            Some(buf.cursor_position())
        }
        1 => {
            vim.mode = Mode::Normal;
            buf.set_cursor_position(pos);
            Some(pos)
        }
        _ => {
            vim.mode = Mode::Insert;
            buf.set_cursor_position(start_pos.min(pos));
            Some(buf.cursor_position())
        }
    }
}

pub(crate) fn apply_text_object(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
    operator: char,
    inner: bool,
    target: char,
) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line_str = buf.line_str(pos.line).unwrap_or_default();
    if target == 'w' || target == 'W' {
        let range = text_objects::resolve_word_range(&line_str, pos.col)?;
        let line_start = buf.pos_to_char(Position {
            line: pos.line,
            col: 0,
        });
        let start_char = line_start + range.start;
        let end_char = line_start + range.end;
        match operator {
            'd' => {
                buf.delete_range(start_char, end_char);
                vim.register.text = line_str[range.start..range.end].to_string();
                vim.register.linewise = false;
                vim.mode = Mode::Normal;
            }
            'y' => {
                vim.register.text = line_str[range.start..range.end].to_string();
                vim.register.linewise = false;
                vim.mode = Mode::Normal;
            }
            'c' => {
                buf.delete_range(start_char, end_char);
                vim.mode = Mode::Insert;
            }
            _ => return None,
        }
        buf.set_cursor_position(Position {
            line: pos.line,
            col: range.start,
        });
        return Some(buf.cursor_position());
    }
    let tgt = match target {
        'w' | 'W' => text_objects::TextObjTarget::Word,
        '"' => text_objects::TextObjTarget::QuoteDouble,
        '\'' => text_objects::TextObjTarget::QuoteSingle,
        '`' => text_objects::TextObjTarget::QuoteBacktick,
        '(' | 'b' => text_objects::TextObjTarget::Paren,
        '{' | 'B' => text_objects::TextObjTarget::Brace,
        '[' => text_objects::TextObjTarget::Bracket,
        '<' => text_objects::TextObjTarget::Angle,
        'p' => text_objects::TextObjTarget::Paragraph,
        _ => return None,
    };
    let range = text_objects::resolve_single_line(&line_str, tgt, inner, pos.col)?;
    let line_start = buf.pos_to_char(Position {
        line: pos.line,
        col: 0,
    });
    let start_char = line_start + range.start;
    let end_char = line_start + range.end;
    let removed: String = line_str
        .chars()
        .skip(range.start)
        .take(range.end.saturating_sub(range.start))
        .collect();
    let new_col = range.start;
    match operator {
        'd' => {
            buf.delete_range(start_char, end_char);
            vim.register.text = removed.clone();
            vim.register.linewise = false;
            vim.mode = Mode::Normal;
        }
        'y' => {
            vim.register.text = removed.clone();
            vim.register.linewise = false;
            vim.mode = Mode::Normal;
        }
        'c' => {
            buf.delete_range(start_char, end_char);
            vim.mode = Mode::Insert;
        }
        _ => return None,
    }
    buf.set_cursor_position(Position {
        line: pos.line,
        col: new_col,
    });
    Some(buf.cursor_position())
}

pub(crate) fn apply_find_char(
    workspace: &mut Workspace,
    forward: bool,
    till: bool,
    ch: char,
    count: usize,
) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line_str = buf.line_str(pos.line).unwrap_or_default();
    let chars: Vec<char> = line_str.chars().collect();
    let n = chars.len();
    let mut cur = pos.col.min(n);
    let mut found = 0usize;
    while found < count {
        let next = if forward {
            chars[cur..].iter().position(|&c| c == ch).map(|i| cur + i)
        } else {
            chars[..cur].iter().rposition(|&c| c == ch)
        };
        match next {
            Some(target) => {
                cur = target;
                found += 1;
                if found < count {
                    if forward {
                        cur = cur.saturating_add(1).min(n);
                    } else {
                        cur = cur.saturating_sub(1);
                    }
                }
            }
            None => break,
        }
    }
    if till && cur > 0 {
        cur -= 1;
    }
    cur = cur.min(n);
    buf.set_cursor_position(Position {
        line: pos.line,
        col: cur,
    });
    Some(Position {
        line: pos.line,
        col: cur,
    })
}

pub(crate) fn apply_toggle_comment(workspace: &mut Workspace) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line = pos.line;
    let line_str = buf.line_str(line).unwrap_or_default();
    let orig = line_str.clone();
    let prefix = comment_prefix(buf.language);
    let trimmed = line_str.trim_start();
    let new_line = if let Some(p) = prefix
        && trimmed.starts_with(p)
    {
        let after = trimmed[p.len()..].trim_start();
        format!(
            "{}{after}",
            line_str
                .get(..line_str.len().saturating_sub(trimmed.len()))
                .unwrap_or("")
        )
    } else if let Some(p) = prefix {
        format!("{p} {}", line_str)
    } else {
        line_str
    };
    if new_line != orig {
        let start = buf.pos_to_char(Position { line, col: 0 });
        let end = start + orig.chars().count();
        buf.delete_range(start, end);
        buf.insert_str(Position { line, col: 0 }, &new_line);
    }
    Some(Position { line, col: pos.col })
}

pub(crate) fn apply_substitute(
    workspace: &mut Workspace,
    pattern: String,
    replacement: String,
    global: bool,
    whole_buffer: bool,
) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    if whole_buffer {
        let line_count = buf.line_count();
        let mut changed = false;
        for line in 0..line_count {
            if substitute_line(buf, line, &pattern, &replacement, global) {
                changed = true;
            }
        }
        if changed {
            buf.set_cursor_position(Position::origin());
        }
        Some(buf.cursor_position())
    } else {
        let pos = buf.cursor_position();
        let _changed = substitute_line(buf, pos.line, &pattern, &replacement, global);
        Some(buf.cursor_position())
    }
}
