//! Mode-specific key handlers for [`EditorSession`]: Replace mode and the
//! fuzzy file picker. Split out of `session.rs` so both files stay well
//! under the 300 LOC hard cap.
//!
//! Both handlers return `EditorCommand`s; `session.rs` feeds them to
//! `execute_commands` exactly as before the split.

use meow_core::{EditorCommand, KeyInput, Mode, Position};

use crate::session::EditorSession;

impl EditorSession {
    /// Handle one key press in Replace mode.
    ///
    /// Typing overwrites characters in place (appending past EOL). `<BS>`
    /// restores the exact original overwritten character. `<Esc>` commits the
    /// Replace session as a single atomic undo step.
    pub(crate) fn handle_replace_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        let buf = match self.workspace.active_buffer_mut() {
            Some(b) => b,
            None => return cmds,
        };
        let pos = buf.cursor_position();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                // Commit the replace session as one atomic undo step.
                buf.end_insert_session();
                self.vim.dot_end_insert();
                cmds.push(EditorCommand::SetMode(Mode::Normal));
                self.vim.mode = Mode::Normal;
            }
            KeyInput::Backspace => {
                if self.vim.replace_pos > 0 {
                    self.vim.replace_pos -= 1;
                    let orig_ch = self
                        .vim
                        .replace_original
                        .chars()
                        .nth(self.vim.replace_pos)
                        .unwrap_or('\0');
                    // Restore the original character at cursor-1.
                    let char_idx = buf.pos_to_char(pos);
                    if char_idx > 0 {
                        buf.delete_range(char_idx - 1, char_idx);
                        let insert_pos = buf.char_to_pos(char_idx - 1);
                        buf.insert_str(insert_pos, &orig_ch.to_string());
                        buf.set_cursor_position(insert_pos);
                    }
                }
            }
            KeyInput::Char(c) => {
                let char_idx = buf.pos_to_char_inclusive(pos);
                let line_len = buf.line_len(pos.line).unwrap_or(0);
                if char_idx < line_len {
                    // Overwrite the character at cursor.
                    buf.delete_range(char_idx, char_idx + 1);
                    buf.insert_str(
                        Position {
                            line: pos.line,
                            col: pos.col,
                        },
                        &c.to_string(),
                    );
                } else {
                    // Append past end of line.
                    buf.insert_str(pos, &c.to_string());
                }
                self.vim.replace_pos += 1;
            }
            _ => {}
        }

        cmds
    }

    /// Handle one key press while the fuzzy file picker is focused.
    ///
    /// `Enter` opens the exact highlighted row: `file_picker_selected` indexes
    /// the same directory-free list the picker renders
    /// ([`crate::workspace_search::fuzzy_match_files`]), so the row on
    /// screen and the file that opens can never disagree.
    pub(crate) fn handle_file_picker_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                vec![EditorCommand::SetMode(Mode::Normal)]
            }
            KeyInput::Enter => {
                let query = self.vim.command_buf.clone();
                let matches = crate::workspace_search::fuzzy_match_files(&self.workspace, &query);
                match matches
                    .get(self.vim.file_picker_selected)
                    .or_else(|| matches.first())
                {
                    Some(path) => vec![
                        EditorCommand::OpenFile(path.clone()),
                        EditorCommand::SetMode(Mode::Normal),
                    ],
                    None => vec![EditorCommand::SetMode(Mode::Normal)],
                }
            }
            KeyInput::Backspace => {
                self.vim.command_buf.pop();
                // Reset selection to top when the filter changes.
                self.vim.file_picker_selected = 0;
                Vec::new()
            }
            KeyInput::Char(c) => {
                self.vim.command_buf.push(*c);
                // Reset selection to top when the filter changes.
                self.vim.file_picker_selected = 0;
                Vec::new()
            }
            KeyInput::Down | KeyInput::Ctrl('j') => {
                // Clamp selection within the visible match list (14 rows).
                self.vim.file_picker_selected =
                    self.vim.file_picker_selected.saturating_add(1).min(13);
                Vec::new()
            }
            KeyInput::Up | KeyInput::Ctrl('k') => {
                self.vim.file_picker_selected = self.vim.file_picker_selected.saturating_sub(1);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }
}
