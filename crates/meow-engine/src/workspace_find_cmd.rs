use crate::vim::{RegisterKind, VimEngine};
use crate::workspace::Workspace;
use meow_core::{Buffer, Mode, Position};

/// Find the target position of `f`/`F`/`t`/`T` on the current line without
/// moving the cursor. `till = true` stops *before* the matched character.
/// When the cursor starts *on* the target char and searching forward, skip to
/// the next occurrence (matching Neovim's `f` repeat semantics).
pub(crate) fn find_target_position(
    buf: &Buffer,
    pos: Position,
    forward: bool,
    till: bool,
    ch: char,
    count: usize,
) -> Option<Position> {
    let line_str = buf.line_str(pos.line).unwrap_or_default();
    let chars: Vec<char> = line_str.chars().collect();
    let n = chars.len();
    let mut cur = pos.col.min(n);
    let mut found = 0usize;
    let start_on_target = forward && cur < n && chars[cur] == ch;
    while found < count {
        let search_from = if found == 0 && start_on_target {
            cur.saturating_add(1).min(n)
        } else {
            cur
        };
        let next = if forward {
            chars[search_from..]
                .iter()
                .position(|&c| c == ch)
                .map(|i| search_from + i)
        } else {
            chars[..search_from].iter().rposition(|&c| c == ch)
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
    Some(Position {
        line: pos.line,
        col: cur,
    })
}

/// Apply `f`/`F`/`t`/`T` with count, moving the cursor to the found character.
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
    let start_on_target = forward && cur < n && chars[cur] == ch;
    while found < count {
        let search_from = if found == 0 && start_on_target {
            cur.saturating_add(1).min(n)
        } else {
            cur
        };
        let next = if forward {
            chars[search_from..]
                .iter()
                .position(|&c| c == ch)
                .map(|i| search_from + i)
        } else {
            chars[..search_from].iter().rposition(|&c| c == ch)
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

/// Operator + find: `d`/`c`/`y` followed by `f`/`F`/`t`/`T`. Operates on the
/// range from the cursor to the found character (inclusive for `f`/`F`,
/// exclusive for `t`/`T`). The cursor stays at the start of the operated range.
pub(crate) fn apply_find_operator(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
    forward: bool,
    till: bool,
    ch: char,
    count: usize,
    op: crate::vim::Operator,
) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let target = find_target_position(buf, pos, forward, till, ch, count)?;
    let start_char = buf.pos_to_char(pos);
    let end_char = buf.pos_to_char(target) + 1;
    let line_str = buf.line_str(pos.line).unwrap_or_default();
    let text: String = line_str
        .chars()
        .skip(pos.col)
        .take(target.col.saturating_add(1).saturating_sub(pos.col))
        .collect();
    let reg_name = vim.pending_register.take();
    vim.store_register(reg_name, text, RegisterKind::Charwise);
    match op {
        crate::vim::Operator::Delete | crate::vim::Operator::Change => {
            buf.delete_range(start_char, end_char);
            buf.set_cursor_position(pos);
            if matches!(op, crate::vim::Operator::Change) {
                vim.mode = Mode::Insert;
            }
            Some(buf.cursor_position())
        }
        crate::vim::Operator::Yank => Some(buf.cursor_position()),
        _ => None,
    }
}
