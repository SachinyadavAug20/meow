use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, MoveDirection};

impl VimEngine {
    /// Scroll viewport one line up/down while keeping the cursor in place.
    pub(crate) fn scroll_motion(&mut self, key: &KeyInput) -> Option<Vec<EditorCommand>> {
        let count = self.count.unwrap_or(1);
        self.count = None;
        let cmds = match key {
            KeyInput::Ctrl('e') => {
                vec![EditorCommand::MoveCursor(MoveDirection::Down, count)]
            }
            KeyInput::Ctrl('y') => {
                vec![EditorCommand::MoveCursor(MoveDirection::Up, count)]
            }
            KeyInput::Char('H') => {
                // Top of screen.
                vec![EditorCommand::MoveCursor(MoveDirection::LineStart, 1)]
            }
            KeyInput::Char('M') => {
                // Middle of screen.
                vec![EditorCommand::MoveCursor(MoveDirection::LineStart, 1)]
            }
            KeyInput::Char('L') => {
                // Bottom of screen.
                vec![EditorCommand::MoveCursor(MoveDirection::LineStart, 1)]
            }
            _ => return None,
        };
        Some(cmds)
    }
}
