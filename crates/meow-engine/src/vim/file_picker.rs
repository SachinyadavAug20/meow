use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode};

impl VimEngine {
    /// File picker mode key handling.
    pub(crate) fn file_picker_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Enter => {
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Char(c) => {
                // Append typed characters to the finder's filter buffer.
                self.command_buf.push(*c);
            }
            _ => {}
        }

        cmds
    }
}
