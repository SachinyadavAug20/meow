use crate::vim::{RegisterKind, VimEngine, text_objects};
use crate::workspace::Workspace;
use crate::workspace_edits::apply_linewise_delete;
use crate::workspace_number::{comment_prefix, substitute_line};
use meow_core::{Mode, MoveDirection, Position};
use text_objects::TextObjTarget;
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
    let linewise = matches!(
        dir,
        MoveDirection::Up
            | MoveDirection::Down
            | MoveDirection::DocumentStart
            | MoveDirection::DocumentEnd
    ) || (kind != 0 && dir == MoveDirection::LineEnd);
    if linewise && kind == 0 {
        if pos.line == start_pos.line {
            // Motion couldn't advance (document edge, e.g. `dj` on the last
            // line or `dk` on the first). Neovim aborts the operation: no-op.
            return None;
        }
        // Linewise delete spans the inclusive range [top, bottom]. For `dj`
        // (Down) the motion lands on the bottom line; for `dk` (Up) it lands on
        // the top line, so flip the bounds accordingly.
        let (top, bottom) = match dir {
            MoveDirection::Down => (start_pos.line, pos.line),
            MoveDirection::Up => (pos.line, start_pos.line),
            _ => (start_pos.line.min(pos.line), start_pos.line.max(pos.line)),
        };
        return apply_linewise_delete(workspace, vim, top, bottom - top + 1);
    }
    let start_char = buf.pos_to_char(start_pos);
    let mut end_char = buf.pos_to_char_inclusive(pos);
    let text = buf.text_between(start_pos, pos);
    if dir == MoveDirection::WordEnd || dir == MoveDirection::WordEndBig {
        end_char = end_char.saturating_add(1);
    }
    if dir == MoveDirection::LineEnd {
        end_char = end_char.saturating_add(1);
    }
    if kind != 1 {
        // Group change operations (kind==2) into a single undo transaction so
        // `c<motion>` / `ciw` + typing + `<Esc>` undoes in one `u`.
        if kind == 2 {
            buf.begin_transaction();
        }
        buf.delete_range(start_char.min(end_char), start_char.max(end_char));
    }
    let reg_name = vim.pending_register.take();
    let linewise_kind = if linewise || dir == MoveDirection::LineEnd {
        RegisterKind::Linewise
    } else {
        RegisterKind::Charwise
    };
    vim.store_register(reg_name, text.clone(), linewise_kind);
    // Yank also updates the "0 register.
    if kind == 1 && reg_name.is_none() {
        vim.registers.yank.text = text;
        vim.registers.yank.kind = linewise_kind;
    }
    match kind {
        0 => {
            buf.set_cursor_position(start_pos);
            Some(buf.cursor_position())
        }
        1 => {
            vim.mode = Mode::Normal;
            // Yank leaves the cursor at the start of the yanked text (vim
            // behavior), not at the end of the motion.
            buf.set_cursor_position(start_pos);
            Some(buf.cursor_position())
        }
        _ => {
            vim.mode = Mode::Insert;
            buf.set_cursor_position(start_pos.min(pos));
            Some(buf.cursor_position())
        }
    }
}
/// Apply a text object (`di"`, `ci{`, `yiw`, ...). `operator` is one of `d`,
/// `c`, `y`, `>`, `<`.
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
        let mut range = text_objects::resolve_word_range(&line_str, pos.col)?;
        if !inner {
            // `aw`/`aW` includes trailing whitespace after the word.
            let chars: Vec<char> = line_str.chars().collect();
            let n = chars.len();
            let mut end = range.end;
            while end < n && chars[end].is_whitespace() {
                end += 1;
            }
            range.end = end;
        }
        let line_start = buf.pos_to_char(Position {
            line: pos.line,
            col: 0,
        });
        let start_char = line_start + range.start;
        let end_char = line_start + range.end;
        match operator {
            'd' => {
                buf.delete_range(start_char, end_char);
                let reg_name = vim.pending_register.take();
                vim.store_register(
                    reg_name,
                    line_str[range.start..range.end].to_string(),
                    RegisterKind::Charwise,
                );
                vim.mode = Mode::Normal;
            }
            'y' => {
                let reg_name = vim.pending_register.take();
                vim.store_register(
                    reg_name,
                    line_str[range.start..range.end].to_string(),
                    RegisterKind::Charwise,
                );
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
    let mut range_start = range.start;
    let range_end = range.end;
    // Around-quote (`a"`/`ca"`/`da"`): when the pair is located by seeking
    // forward (cursor not inside a quote), Neovim includes leading whitespace
    // before the opening quote, e.g. `ca"` on `say "hi"` deletes ` "hi"`.
    if !inner
        && matches!(
            tgt,
            TextObjTarget::QuoteDouble | TextObjTarget::QuoteSingle | TextObjTarget::QuoteBacktick
        )
    {
        let chars: Vec<char> = line_str.chars().collect();
        while range_start > 0 && chars[range_start - 1].is_whitespace() {
            range_start -= 1;
        }
    }
    let start_char = line_start + range_start;
    let end_char = line_start + range_end;
    let removed: String = line_str
        .chars()
        .skip(range_start)
        .take(range_end.saturating_sub(range_start))
        .collect();
    let new_col = range_start;
    match operator {
        'd' => {
            buf.delete_range(start_char, end_char);
            let reg_name = vim.pending_register.take();
            vim.store_register(reg_name, removed.clone(), RegisterKind::Charwise);
            vim.mode = Mode::Normal;
        }
        'y' => {
            let reg_name = vim.pending_register.take();
            vim.store_register(reg_name, removed.clone(), RegisterKind::Charwise);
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_substitute(
    workspace: &mut Workspace,
    pattern: String,
    replacement: String,
    global: bool,
    whole_buffer: bool,
    range_start: usize,
    range_end: usize,
    _confirm: bool,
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
    } else if range_start > 0 || range_end > 0 {
        // Ranged substitute :'<,'>s/old/new/g — operate on [range_start, range_end].
        let end = range_end.min(buf.line_count().saturating_sub(1));
        if range_start > end {
            return Some(buf.cursor_position());
        }
        let mut changed = false;
        for line in range_start..=end {
            if substitute_line(buf, line, &pattern, &replacement, global) {
                changed = true;
            }
        }
        if changed {
            buf.set_cursor_position(Position {
                line: range_start,
                col: 0,
            });
        }
        Some(buf.cursor_position())
    } else {
        let pos = buf.cursor_position();
        let _changed = substitute_line(buf, pos.line, &pattern, &replacement, global);
        Some(buf.cursor_position())
    }
}
