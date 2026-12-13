use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};

impl VimEngine {
    /// Insert mode key handling.
    pub(crate) fn insert_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.mode = Mode::Normal;
                self.operator = None;
                self.count = None;
                // Clamp cursor back 1 col like Vim
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Left, 1));
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Enter => {
                cmds.push(EditorCommand::InsertNewline);
                // Smart auto-indent: match previous line's leading whitespace
                cmds.push(EditorCommand::InsertText("    ".to_string()));
            }
            KeyInput::Backspace => {
                cmds.push(EditorCommand::DeleteBackward);
            }
            KeyInput::Delete => {
                cmds.push(EditorCommand::DeleteForward);
            }
            KeyInput::Tab => {
                cmds.push(EditorCommand::InsertText("    ".to_string()));
            }
            KeyInput::Char(c) => {
                cmds.push(EditorCommand::InsertText(c.to_string()));
            }
            KeyInput::Ctrl('w') => {
                // Delete word before cursor
                cmds.push(EditorCommand::MoveCursor(MoveDirection::WordBackward, 1));
                cmds.push(EditorCommand::DeleteSelection);
            }
            KeyInput::Ctrl('u') => {
                // Delete to line start
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
                cmds.push(EditorCommand::DeleteSelection);
            }
            KeyInput::Up | KeyInput::Down | KeyInput::Left | KeyInput::Right => {
                let dir = match key {
                    KeyInput::Up => MoveDirection::Up,
                    KeyInput::Down => MoveDirection::Down,
                    KeyInput::Left => MoveDirection::Left,
                    KeyInput::Right => MoveDirection::Right,
                    _ => MoveDirection::Down,
                };
                cmds.push(EditorCommand::MoveCursor(dir, 1));
            }
            _ => {}
        }

        cmds
    }
}
