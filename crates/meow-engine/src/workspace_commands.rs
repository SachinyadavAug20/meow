use meow_core::{EditorCommand, Position};

use super::Workspace;

impl Workspace {
    /// Apply an editor command to the workspace / active buffer.
    ///
    /// Returns the new cursor position when the command moves the cursor, so
    /// the UI layer can refresh the selection.
    pub fn apply_command(&mut self, cmd: EditorCommand) -> Option<Position> {
        match cmd {
            EditorCommand::InsertText(text) => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let ch = text.chars().next().unwrap_or(' ');
                let new_pos = buf.insert_char(pos, ch);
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
            EditorCommand::DeleteSelection => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let char_idx = buf.pos_to_char(pos);
                if char_idx < buf.len_chars() {
                    buf.delete_range(char_idx, char_idx + 1);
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
            EditorCommand::SetMode(_)
            | EditorCommand::SetSelection(_)
            | EditorCommand::MoveCursor(_, _)
            | EditorCommand::OpenFilePicker
            | EditorCommand::Quit => None,
        }
    }
}
