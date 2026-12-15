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
            KeyInput::Char('n') => {
                // Jump to next match while staying in search mode.
                if let Some((_, fwd)) = &self.last_search {
                    cmds.push(EditorCommand::FindNext { forward: *fwd });
                }
            }
            KeyInput::Char('N') => {
                // Jump to previous match while staying in search mode.
                if let Some((_, fwd)) = &self.last_search {
                    cmds.push(EditorCommand::FindNext { forward: !*fwd });
                }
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
                // Handle \c / \C case override at the end of the search buffer.
                if self.search_buf.ends_with("\\c") {
                    self.search_force_ic = Some(true);
                    self.search_buf.truncate(self.search_buf.len() - 2);
                } else if self.search_buf.ends_with("\\C") {
                    self.search_force_ic = Some(false);
                    self.search_buf.truncate(self.search_buf.len() - 2);
                } else {
                    self.search_force_ic = None;
                }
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
