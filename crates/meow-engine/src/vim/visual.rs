use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};

impl VimEngine {
    /// Visual mode key handling.
    pub(crate) fn visual_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                cmds.push(EditorCommand::SetMode(Mode::Normal));
                self.mode = Mode::Normal;
            }
            KeyInput::Char('o') => {
                // Swap anchor/head - simplified
            }
            KeyInput::Char('d') | KeyInput::Char('x') => {
                // Remember whether we were in Visual-line mode so `DeleteSelection`
                // can delete whole lines linewise after `self.mode` is reset.
                self.visual_was_linewise = self.mode == Mode::VisualLine;
                cmds.push(EditorCommand::DeleteSelection);
                cmds.push(EditorCommand::SetMode(Mode::Normal));
                self.mode = Mode::Normal;
            }
            KeyInput::Char('c') => {
                cmds.push(EditorCommand::DeleteSelection);
                cmds.push(EditorCommand::SetMode(Mode::Insert));
                self.mode = Mode::Insert;
            }
            KeyInput::Char('y') => {
                cmds.push(EditorCommand::SetMode(Mode::Normal));
                self.mode = Mode::Normal;
            }
            KeyInput::Char('>') => {
                cmds.push(EditorCommand::SetMode(Mode::Normal));
                // Indent handled by operator
            }
            KeyInput::Char('<') => {
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Char('p') => {
                cmds.push(EditorCommand::InsertText(self.register.text.clone()));
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Char('h')
            | KeyInput::Char('j')
            | KeyInput::Char('k')
            | KeyInput::Char('l')
            | KeyInput::Char('w')
            | KeyInput::Char('b')
            | KeyInput::Char('$')
            | KeyInput::Char('0')
            | KeyInput::Char('^')
            | KeyInput::Char('g')
            | KeyInput::Char('G') => {
                // Visual motions extend selection
                let dir = match key {
                    KeyInput::Char('h') => MoveDirection::Left,
                    KeyInput::Char('j') => MoveDirection::Down,
                    KeyInput::Char('k') => MoveDirection::Up,
                    KeyInput::Char('l') => MoveDirection::Right,
                    KeyInput::Char('w') => MoveDirection::WordForward,
                    KeyInput::Char('b') => MoveDirection::WordBackward,
                    KeyInput::Char('$') => MoveDirection::LineEnd,
                    KeyInput::Char('0') => MoveDirection::LineStart,
                    KeyInput::Char('g') => MoveDirection::DocumentStart,
                    KeyInput::Char('G') => MoveDirection::DocumentEnd,
                    _ => MoveDirection::Down,
                };
                cmds.push(EditorCommand::MoveCursor(dir, 1));
            }
            _ => {}
        }

        cmds
    }
}
