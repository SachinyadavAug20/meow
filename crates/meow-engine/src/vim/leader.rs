use meow_core::{EditorCommand, KeyInput};

use super::{PendingKey, VimEngine};

impl VimEngine {
    /// Leader key shortcuts (`<Space> X`).
    pub(crate) fn leader_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        match key {
            KeyInput::Char('e') => {
                cmds.push(EditorCommand::ToggleSidebar);
            }
            KeyInput::Char('f') => {
                cmds.push(EditorCommand::OpenFilePicker);
            }
            KeyInput::Char('w') => {
                cmds.push(EditorCommand::SaveBuffer);
            }
            KeyInput::Char('q') => {
                cmds.push(EditorCommand::Quit);
            }
            KeyInput::Char('b') => {
                self.pending = PendingKey::Leader; // wait for n/p/d
            }
            _ => {}
        }
        cmds
    }
}
