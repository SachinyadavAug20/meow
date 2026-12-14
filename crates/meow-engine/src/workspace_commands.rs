use crate::vim::VimEngine;
use crate::workspace_edits::apply_edit;
use crate::workspace_search::{find_next_match, word_under_cursor};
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
                    // Use inclusive positioning so a cursor sitting at col ==
                    // line_len (insert-mode end of line) deletes the last char.
                    let char_idx = buf.pos_to_char_inclusive(pos);
                    buf.delete_range(char_idx.saturating_sub(1), char_idx);
                    Some(buf.char_to_pos(char_idx.saturating_sub(1)))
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
            EditorCommand::FindNext { forward } => {
                let buf = self.active_buffer_mut()?;
                // During live incremental search, use the as-typed `search_buf`
                // instead of the committed `last_search`.
                let pattern = if matches!(vim.mode, Mode::Search { .. }) {
                    vim.search_buf.as_str()
                } else {
                    vim.last_search
                        .as_ref()
                        .map(|(p, _)| p.as_str())
                        .unwrap_or("")
                };
                if pattern.is_empty() {
                    return None;
                }
                let pos = buf.cursor_position();
                let new_pos = find_next_match(buf, pattern, pos, forward)?;
                buf.set_cursor_position(new_pos);
                Some(new_pos)
            }
            EditorCommand::SearchWord { forward } => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let word = word_under_cursor(buf, pos)?;
                vim.last_search = Some((word.clone(), forward));
                let new_pos = find_next_match(buf, &word, pos, forward)?;
                buf.set_cursor_position(new_pos);
                Some(new_pos)
            }
            EditorCommand::ClearSearch => {
                vim.last_search = None;
                None
            }
            EditorCommand::SetMode(mode) => {
                let was_input = matches!(vim.mode, Mode::Insert | Mode::Replace);
                vim.mode = mode;
                if was_input
                    && matches!(mode, Mode::Normal)
                    && let Some(buf) = self.active_buffer_mut()
                {
                    let pos = buf.cursor_position();
                    let line_len = buf.line_len(pos.line).unwrap_or(0);
                    let new_col = pos.col.saturating_sub(1).min(line_len.saturating_sub(1));
                    buf.set_cursor_position(Position {
                        line: pos.line,
                        col: new_col,
                    });
                }
                None
            }
            EditorCommand::SetSelection(_)
            | EditorCommand::SwapSelection
            | EditorCommand::OpenFilePicker
            | EditorCommand::Quit { .. } => None,
            EditorCommand::MoveCursor(dir, count) => {
                let buf = self.active_buffer_mut()?;
                let mut pos = buf.cursor_position();
                for _ in 0..count {
                    pos = buf.move_cursor(pos, dir);
                }
                buf.set_cursor_position(pos);
                // Extend the selection head in visual modes; caret otherwise.
                // The anchor stays fixed at the position where visual mode started.
                let sel = if matches!(vim.mode, Mode::Visual | Mode::VisualLine) {
                    Selection::new(selection.anchor, pos)
                } else {
                    Selection::caret(pos)
                };
                *selection = sel;
                Some(pos)
            }
            EditorCommand::MoveCursorTo(pos) => {
                let buf = self.active_buffer_mut()?;
                buf.set_cursor_position(pos);
                let sel = if matches!(vim.mode, Mode::Visual | Mode::VisualLine) {
                    Selection::new(selection.anchor, pos)
                } else {
                    Selection::caret(pos)
                };
                *selection = sel;
                Some(pos)
            }
            _ => apply_edit(self, vim, selection, cmd),
        }
    }
}
