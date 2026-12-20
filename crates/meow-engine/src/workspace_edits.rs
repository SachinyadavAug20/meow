use crate::vim::{Operator, RegisterKind, VimEngine};
use crate::workspace::Workspace;
use crate::workspace_commands_cmd::apply_cmd_ext;
use crate::workspace_commands_cmd2::apply_cmd_ext2;
use crate::workspace_edits_cmd::{
    apply_motion_cmd, apply_substitute, apply_text_object, apply_toggle_comment,
};
use crate::workspace_find_cmd::{apply_find_char, apply_find_operator};
use crate::workspace_line_ops::{
    apply_change_line, apply_join_lines, apply_open_line_above, apply_open_line_below,
    apply_replace_char,
};
use crate::workspace_line_put::{
    apply_delete_char, apply_match_bracket, apply_put, apply_toggle_case,
};
use crate::workspace_number::edit_number;
use meow_core::{EditorCommand, Mode, MoveDirection, Position, Selection};

pub(crate) fn apply_edit(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
    selection: &mut Selection,
    cmd: EditorCommand,
) -> Option<Position> {
    match cmd {
        EditorCommand::DeleteMotion(dir, count) => apply_motion_cmd(workspace, vim, 0, dir, count),
        EditorCommand::DeleteSelection => {
            // Visual-line mode deletes whole lines linewise. `vim.mode` has
            // already been reset to `Normal` by the time this command runs, so
            // we consult the flag set by visual mode instead.
            let buf = workspace.active_buffer_mut()?;
            if vim.visual_was_linewise {
                vim.visual_was_linewise = false;
                // `selection.start()` is the inclusive top line of the
                // Visual-line selection. `selection.end().line` is an exclusive
                // end marker for a plain `V` (cursor stays at the anchor), but
                // becomes an inclusive selected line once the cursor is moved
                // onto it (`Vj`, `Vjj`, ...).
                let start_line = selection.start().line;
                let head_line = selection.end().line;
                let end_inclusive = if buf.cursor_position().line == head_line {
                    head_line
                } else {
                    head_line.saturating_sub(1)
                };
                let end_line = buf.line_count().min(end_inclusive);
                let count = end_line.saturating_sub(start_line).saturating_add(1);
                if count == 0 {
                    return Some(buf.cursor_position());
                }
                return apply_linewise_delete(workspace, vim, start_line, count);
            }
            let start = buf.pos_to_char(selection.start());
            let end = buf.pos_to_char(selection.end());
            if start < end {
                buf.delete_range(start, end);
                buf.set_cursor_position(selection.start());
                vim.mode = Mode::Normal;
            } else {
                let char_idx = buf.pos_to_char(buf.cursor_position());
                if char_idx < buf.len_chars() {
                    buf.delete_range(char_idx, char_idx + 1);
                }
            }
            Some(buf.cursor_position())
        }
        EditorCommand::DeleteLine { count } => {
            let start_line = workspace
                .active_buffer()
                .map(|b| b.cursor_position().line)
                .unwrap_or(0);
            apply_linewise_delete(workspace, vim, start_line, count)
        }
        EditorCommand::YankMotion(dir, count) => apply_motion_cmd(workspace, vim, 1, dir, count),
        EditorCommand::ChangeMotion(dir, count) => apply_motion_cmd(workspace, vim, 2, dir, count),
        EditorCommand::DeleteToEndOfLine => {
            apply_motion_cmd(workspace, vim, 0, MoveDirection::LineEnd, 1)
        }
        EditorCommand::TextObject {
            operator,
            inner,
            target,
        } => apply_text_object(workspace, vim, operator, inner, target),
        EditorCommand::FindChar {
            forward,
            till,
            ch,
            count,
        } => apply_find_char(workspace, forward, till, ch, count),
        EditorCommand::FindOp {
            operator,
            forward,
            till,
            ch,
            count,
        } => {
            let op = match operator {
                'd' => Operator::Delete,
                'c' => Operator::Change,
                'y' => Operator::Yank,
                _ => Operator::Delete,
            };
            apply_find_operator(workspace, vim, forward, till, ch, count, op)
        }
        EditorCommand::ToggleComment => apply_toggle_comment(workspace),
        EditorCommand::IncNumber { count } => {
            let buf = workspace.active_buffer_mut()?;
            let pos = buf.cursor_position();
            edit_number(buf, pos, count as i64)
        }
        EditorCommand::DecNumber { count } => {
            let buf = workspace.active_buffer_mut()?;
            let pos = buf.cursor_position();
            edit_number(buf, pos, -(count as i64))
        }
        EditorCommand::SetMark(c) => {
            let buf = workspace.active_buffer_mut()?;
            vim.marks.insert(c, buf.cursor_position());
            None
        }
        EditorCommand::JumpToMark(c) => {
            let buf = workspace.active_buffer_mut()?;
            if let Some(mark_pos) = vim.marks.get(&c).copied() {
                buf.set_cursor_position(mark_pos);
                let sel = if matches!(vim.mode, Mode::Visual | Mode::VisualLine) {
                    Selection::new(Selection::caret(mark_pos).head, mark_pos)
                } else {
                    Selection::caret(mark_pos)
                };
                *selection = sel;
                Some(mark_pos)
            } else {
                None
            }
        }
        EditorCommand::Substitute {
            pattern,
            replacement,
            global,
            whole_buffer,
            range_start,
            range_end,
            confirm,
        } => apply_substitute(
            workspace,
            pattern,
            replacement,
            global,
            whole_buffer,
            range_start,
            range_end,
            confirm,
        ),
        EditorCommand::OpenLineBelow => apply_open_line_below(workspace),
        EditorCommand::OpenLineAbove => apply_open_line_above(workspace),
        EditorCommand::JoinLines { add_space } => apply_join_lines(workspace, add_space),
        EditorCommand::ReplaceChar(ch) => apply_replace_char(workspace, ch),
        EditorCommand::ChangeLine => apply_change_line(workspace, vim),
        EditorCommand::Put { after } => apply_put(workspace, vim, after),
        EditorCommand::DeleteChar { after } => apply_delete_char(workspace, vim, after),
        EditorCommand::ToggleCase => apply_toggle_case(workspace),
        EditorCommand::MatchBracket => apply_match_bracket(workspace),
        EditorCommand::IndentMotion(dir, count) => {
            let buf = workspace.active_buffer_mut()?;
            let pos = buf.cursor_position();
            let mut end = pos;
            for _ in 0..count.saturating_sub(1) {
                end = buf.move_cursor(end, dir);
            }
            let top = pos.line.min(end.line);
            let bottom = pos.line.max(end.line);
            // Indent each affected line by one level. A hard tab matches
            // nvim's default (`expandtab` off).
            for line in (top..=bottom).rev() {
                buf.insert_str(Position { line, col: 0 }, "\t");
            }
            buf.set_cursor_position(Position { line: top, col: 0 });
            Some(buf.cursor_position())
        }
        EditorCommand::OutdentMotion(dir, count) => {
            let buf = workspace.active_buffer_mut()?;
            let pos = buf.cursor_position();
            let mut end = pos;
            for _ in 0..count.saturating_sub(1) {
                end = buf.move_cursor(end, dir);
            }
            let top = pos.line.min(end.line);
            let bottom = pos.line.max(end.line);
            for line in (top..=bottom).rev() {
                if let Some(s) = buf.line_str(line) {
                    let stripped = s.trim_start_matches([' ', '\t']);
                    let removed = s.chars().count().saturating_sub(stripped.chars().count());
                    let remove_cols = removed.min(1);
                    if remove_cols > 0 {
                        let start = buf.pos_to_char(Position { line, col: 0 });
                        buf.delete_range(start, start + remove_cols);
                    }
                }
            }
            buf.set_cursor_position(Position { line: top, col: 0 });
            Some(buf.cursor_position())
        }
        _ => apply_cmd_ext(workspace, vim, selection, cmd.clone())
            .or_else(|| apply_cmd_ext2(workspace, vim, selection, cmd)),
    }
}

/// Linewise delete of `count` whole lines starting at `start_line`.
///
/// Yanks the deleted text (linewise) into the unnamed register and repositions
/// the cursor. Handles three edge cases so no phantom empty line remains at the
/// bottom of the buffer and `u` restores the exact deleted text:
///
/// * Only line in a 1-line buffer: clears the line to `""`, cursor stays at
///   `(0, 0)`.
/// * Last line of a multi-line buffer (`start_line == line_count - 1`):
///   deletes from the newline that terminates the previous line through EOF,
///   then moves the cursor to `(start_line - 1, 0)`.
/// * Everywhere else: deletes `[start_line, start_line + count)` linewise and
///   leaves the cursor at `(start_line, 0)`.
pub(crate) fn apply_linewise_delete(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
    start_line: usize,
    count: usize,
) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let line_count = buf.line_count();
    if line_count == 0 || start_line >= line_count || count == 0 {
        return None;
    }

    let end_line = (start_line + count).min(line_count);
    let n_lines = end_line.saturating_sub(start_line);
    if n_lines == 0 {
        return None;
    }

    buf.begin_transaction();

    // Yank the deleted lines' contents (linewise; paste re-adds newlines).
    let mut yank_text = String::new();
    for i in start_line..end_line {
        if i > start_line {
            yank_text.push('\n');
        }
        yank_text.push_str(&buf.line_str(i).unwrap_or_default());
    }
    let reg_name = vim.pending_register.take();
    vim.store_register(reg_name, yank_text, RegisterKind::Linewise);

    let new_cursor = if start_line == 0 && end_line == line_count {
        // Deleting the entire buffer (only-line, or `dG`-style delete-all).
        // Clearing to "" leaves a single empty line (ropey reports line_count
        // == 1 for an empty rope), so the cursor stays at (0, 0).
        let len = buf.len_chars();
        buf.delete_range(0, len);
        Position::origin()
    } else if end_line == line_count {
        // Deleting through the last line of a multi-line buffer: remove the
        // newline terminating the previous line through EOF.
        let start_char = buf
            .pos_to_char(Position {
                line: start_line,
                col: 0,
            })
            .saturating_sub(1);
        let end_char = buf.len_chars();
        buf.delete_range(start_char, end_char);
        Position {
            line: start_line.saturating_sub(1),
            col: 0,
        }
    } else {
        // Deleting lines strictly above EOF: remove from the start of
        // `start_line` to the start of `end_line` (inclusive of their
        // terminating newlines).
        let start_char = buf.pos_to_char(Position {
            line: start_line,
            col: 0,
        });
        let end_char = buf.pos_to_char(Position {
            line: end_line,
            col: 0,
        });
        buf.delete_range(start_char, end_char);
        Position {
            line: start_line,
            col: 0,
        }
    };

    buf.set_cursor_position(new_cursor);
    buf.commit_transaction();
    Some(buf.cursor_position())
}
