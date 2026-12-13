use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode};

impl VimEngine {
    /// Replace mode key handling.
    pub(crate) fn replace_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Char(c) => {
                cmds.push(EditorCommand::InsertText(c.to_string()));
            }
            KeyInput::Backspace => {
                cmds.push(EditorCommand::DeleteBackward);
            }
            _ => {}
        }

        cmds
    }
}
