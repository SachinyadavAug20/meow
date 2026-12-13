use crate::vim::VimEngine;
use meow_core::{EditorCommand, Mode, Position, Selection};

use super::Workspace;

impl Workspace {
    /// Apply an editor command to the workspace / active buffer.
    ///
    /// `vim` and `selection` are passed in so the engine can update the Vim
    /// register / mode and the view selection directly, keeping the UI layer
    /// thin. Returns the new cursor position when the command moves it.
    pub fn apply_command(
        &mut self,
        vim: &mut VimEngine,
        selection: &mut Selection,
        cmd: EditorCommand,
    ) -> Option<Position> {
        match cmd {
            EditorCommand::InsertText(text) => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let new_pos = buf.insert_str(pos, &text);
                Some(new_pos)
            }
            EditorCommand::InsertNewline => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                buf.insert_str(pos, "\n");
                Some(buf.cursor_position())
            }
            EditorCommand::DeleteBackward => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                if pos.col > 0 {
                    let char_idx = buf.pos_to_char(pos);
                    buf.delete_range(char_idx - 1, char_idx);
                    Some(buf.char_to_pos(char_idx - 1))
                } else {
                    Some(buf.cursor_position())
                }
            }
            EditorCommand::DeleteForward => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let char_idx = buf.pos_to_char(pos);
                buf.delete_range(char_idx, char_idx + 1);
                Some(buf.cursor_position())
            }
            EditorCommand::DeleteToEndOfLine => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let char_idx = buf.pos_to_char(pos);
                let line_len = buf.line_len(pos.line).unwrap_or(0);
                if char_idx < line_len {
                    buf.delete_range(char_idx, line_len);
                }
                Some(buf.cursor_position())
            }
            EditorCommand::DeleteMotion(dir, count) => {
                let buf = self.active_buffer_mut()?;
                let start_pos = buf.cursor_position();
                let mut pos = start_pos;
                for _ in 0..count {
                    pos = buf.move_cursor(pos, dir);
                }
                let start_char = buf.pos_to_char(start_pos);
                let end_char = buf.pos_to_char_inclusive(pos);
                buf.delete_range(start_char.min(end_char), start_char.max(end_char));
                let new_pos = if start_pos.after_or_equal(pos) {
                    start_pos
                } else {
                    pos
                };
                buf.set_cursor_position(new_pos);
                Some(buf.cursor_position())
            }
            EditorCommand::DeleteSelection => {
                let buf = self.active_buffer_mut()?;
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
            EditorCommand::SaveBuffer => {
                let buf = self.active_buffer_mut()?;
                if let Err(e) = buf.save() {
                    self.set_status(format!("Save failed: {e}"));
                } else {
                    self.set_status("Saved".to_string());
                }
                None
            }
            EditorCommand::SaveBufferAs(path) => {
                let buf = self.active_buffer_mut()?;
                match buf.save_as(path) {
                    Ok(()) => self.set_status("Saved".to_string()),
                    Err(e) => self.set_status(format!("Save failed: {e}")),
                }
                None
            }
            EditorCommand::OpenFile(path) => {
                self.open_file(&path);
                None
            }
            EditorCommand::CloseBuffer => {
                self.close_active_buffer();
                None
            }
            EditorCommand::NextBuffer => {
                self.next_buffer();
                None
            }
            EditorCommand::PrevBuffer => {
                self.prev_buffer();
                None
            }
            EditorCommand::ToggleSidebar => {
                self.toggle_sidebar();
                None
            }
            EditorCommand::Undo => {
                let buf = self.active_buffer_mut()?;
                buf.undo()
            }
            EditorCommand::Redo => {
                let buf = self.active_buffer_mut()?;
                buf.redo()
            }
            EditorCommand::StatusMessage(msg) => {
                self.set_status(msg);
                None
            }
            EditorCommand::SetRelativeNumbers(enabled) => {
                self.set_relative_numbers(enabled);
                None
            }
            EditorCommand::SetMode(_)
            | EditorCommand::SetSelection(_)
            | EditorCommand::OpenFilePicker
            | EditorCommand::Quit => None,
            EditorCommand::MoveCursor(dir, count) => {
                let buf = self.active_buffer_mut()?;
                let mut pos = buf.cursor_position();
                for _ in 0..count {
                    pos = buf.move_cursor(pos, dir);
                }
                buf.set_cursor_position(pos);
                // Extend the selection head in visual modes; caret otherwise.
                let sel = if matches!(vim.mode, Mode::Visual | Mode::VisualLine) {
                    Selection::new(selection.head, pos)
                } else {
                    Selection::caret(pos)
                };
                *selection = sel;
                Some(pos)
            }
            EditorCommand::YankMotion(dir, count) => {
                let buf = self.active_buffer_mut()?;
                let start_pos = buf.cursor_position();
                let mut pos = start_pos;
                for _ in 0..count {
                    pos = buf.move_cursor(pos, dir);
                }
                let text = buf.text_between(start_pos, pos);
                vim.register.text = text;
                vim.register.linewise = false;
                vim.mode = Mode::Normal;
                buf.set_cursor_position(pos);
                Some(pos)
            }
            EditorCommand::ChangeMotion(dir, count) => {
                let buf = self.active_buffer_mut()?;
                let start_pos = buf.cursor_position();
                let mut pos = start_pos;
                for _ in 0..count {
                    pos = buf.move_cursor(pos, dir);
                }
                let start_char = buf.pos_to_char(start_pos);
                let end_char = buf.pos_to_char_inclusive(pos);
                buf.delete_range(start_char.min(end_char), start_char.max(end_char));
                vim.mode = Mode::Insert;
                buf.set_cursor_position(start_pos.min(pos));
                Some(buf.cursor_position())
            }
        }
    }
}
