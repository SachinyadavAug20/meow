use crate::vim::VimEngine;
use crate::workspace::Workspace;
use crate::workspace_edits_cmd::{
    apply_find_char, apply_motion_cmd, apply_substitute, apply_text_object, apply_toggle_comment,
};
use crate::workspace_number::edit_number;
use meow_core::{EditorCommand, Mode, Position, Selection};

pub(crate) fn apply_edit(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
    selection: &mut Selection,
    cmd: EditorCommand,
) -> Option<Position> {
    match cmd {
        EditorCommand::DeleteMotion(dir, count) => apply_motion_cmd(workspace, vim, 0, dir, count),
        EditorCommand::DeleteSelection => {
            let buf = workspace.active_buffer_mut()?;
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
        EditorCommand::YankMotion(dir, count) => apply_motion_cmd(workspace, vim, 1, dir, count),
        EditorCommand::ChangeMotion(dir, count) => apply_motion_cmd(workspace, vim, 2, dir, count),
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
        } => apply_substitute(workspace, pattern, replacement, global, whole_buffer),
        _ => None,
    }
}
