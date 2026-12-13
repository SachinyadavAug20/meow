use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode};

impl VimEngine {
    /// Search mode (`/` and `?`) key handling.
    pub(crate) fn search_mode(&mut self, key: &KeyInput, forward: bool) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.search_buf.clear();
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Enter => {
                let pattern = self.search_buf.clone();
                self.search_buf.clear();
                if !pattern.is_empty() {
                    self.last_search = Some((pattern.clone(), forward));
                }
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Backspace => {
                self.search_buf.pop();
            }
            KeyInput::Char(c) => {
                self.search_buf.push(*c);
            }
            _ => {}
        }

        cmds
    }
}
