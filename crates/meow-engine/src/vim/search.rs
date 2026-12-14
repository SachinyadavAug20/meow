use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode};

impl VimEngine {
    /// Search mode (`/` and `?`) key handling.
    ///
    /// Every keystroke immediately previews the nearest match by moving the
    /// cursor (via `FindNext`), so search is live and incremental. `<Enter>`
    /// commits the pattern to `last_search`; `<Esc>` restores the pre-search
    /// cursor position.
    pub(crate) fn search_mode(&mut self, key: &KeyInput, forward: bool) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.search_buf.clear();
                // Restore the cursor position from before the search started.
                cmds.push(EditorCommand::MoveCursorTo(self.search_origin));
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Enter => {
                let pattern = self.search_buf.clone();
                self.search_buf.clear();
                if !pattern.is_empty() {
                    self.last_search = Some((pattern, forward));
                }
                // Jump to the first match and commit.
                cmds.push(EditorCommand::FindNext { forward });
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Backspace => {
                self.search_buf.pop();
                // Re-preview with the shortened pattern.
                if !self.search_buf.is_empty() {
                    cmds.push(EditorCommand::FindNext { forward });
                }
            }
            KeyInput::Char(c) => {
                self.search_buf.push(*c);
                // Preview the nearest match live as the user types.
                if !self.search_buf.is_empty() {
                    cmds.push(EditorCommand::FindNext { forward });
                }
            }
            _ => {}
        }

        cmds
    }
}
