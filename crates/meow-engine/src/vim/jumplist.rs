use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Position};

impl VimEngine {
    /// Add the current cursor position to the jump list (called by the view /
    /// workspace after a significant jump).
    #[allow(dead_code)]
    pub(crate) fn push_jump(&mut self, pos: Position) {
        // Avoid duplicate consecutive entries.
        if self.jumplist.jumps.last() == Some(&pos) {
            return;
        }
        // Truncate forward history when a new jump is added.
        self.jumplist.jumps.truncate(self.jumplist.idx);
        self.jumplist.jumps.push(pos);
        self.jumplist.idx = self.jumplist.jumps.len();
    }

    /// Jump list navigation: `Ctrl-o` (back) / `Ctrl-i` (forward).
    pub(crate) fn jumplist_motion(&mut self, key: &KeyInput) -> Option<Vec<EditorCommand>> {
        let jumps_len = self.jumplist.jumps.len();
        if jumps_len == 0 {
            return None;
        }
        match key {
            KeyInput::Ctrl('o') => {
                // Jump back to previous location.
                if self.jumplist.idx > 0 {
                    self.jumplist.idx -= 1;
                    let pos = self.jumplist.jumps[self.jumplist.idx];
                    Some(vec![EditorCommand::MoveCursorTo(pos)])
                } else {
                    None
                }
            }
            KeyInput::Ctrl('i') => {
                // Jump forward.
                if self.jumplist.idx < jumps_len {
                    let pos = self.jumplist.jumps[self.jumplist.idx];
                    self.jumplist.idx += 1;
                    Some(vec![EditorCommand::MoveCursorTo(pos)])
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}
