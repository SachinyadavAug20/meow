use super::VimEngine;
use crate::vim::count::normal_count;
use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};

impl VimEngine {
    /// Visual mode key handling.
    pub(crate) fn visual_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        // Count accumulation (e.g. `2j`, `5w`).
        if let Some(count_cmds) = normal_count(self, key) {
            return count_cmds;
        }

        let count = self.count.unwrap_or(1);
        self.count = None;

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Char('o') => {
                // Swap anchor and head (cursor) so the user can reposition
                // the active end of the selection.
                cmds.push(EditorCommand::SwapSelection);
            }
            KeyInput::Char('v') => {
                // Switch from VisualLine to Visual (charwise).
                cmds.push(EditorCommand::SetMode(Mode::Visual));
                self.mode = Mode::Visual;
            }
            KeyInput::Char('V') => {
                // Switch from Visual to VisualLine (linewise).
                cmds.push(EditorCommand::SetMode(Mode::VisualLine));
                self.mode = Mode::VisualLine;
            }
            KeyInput::Char(':') => {
                // Enter command mode with the visual range pre-populated.
                // `visual_range` is tracked on `VimEngine` and updated on every
                // visual movement (see `workspace_commands.rs`).
                if let Some((_start, _end)) = self.visual_range {
                    self.command_buf = "'<,'>".to_string();
                }
                cmds.push(EditorCommand::SetMode(Mode::Command));
                self.mode = Mode::Command;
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
            }
            KeyInput::Char('<') => {
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Char('p') => {
                cmds.push(EditorCommand::InsertText(self.register.text.clone()));
                cmds.push(EditorCommand::SetMode(Mode::Normal));
                self.mode = Mode::Normal;
            }
            KeyInput::Char('h')
            | KeyInput::Char('j')
            | KeyInput::Char('k')
            | KeyInput::Char('l')
            | KeyInput::Char('w')
            | KeyInput::Char('b')
            | KeyInput::Char('e')
            | KeyInput::Char('E')
            | KeyInput::Char('W')
            | KeyInput::Char('B')
            | KeyInput::Char('$')
            | KeyInput::Char('0')
            | KeyInput::Char('^')
            | KeyInput::Char('g')
            | KeyInput::Char('G')
            | KeyInput::Enter
            | KeyInput::Up
            | KeyInput::Down
            | KeyInput::Left
            | KeyInput::Right
            | KeyInput::Ctrl('d')
            | KeyInput::Ctrl('u')
            | KeyInput::Ctrl('f')
            | KeyInput::Ctrl('b') => {
                // Visual motions extend the selection head.
                let dir = match key {
                    KeyInput::Char('h') => MoveDirection::Left,
                    KeyInput::Char('j') => MoveDirection::Down,
                    KeyInput::Char('k') => MoveDirection::Up,
                    KeyInput::Char('l') => MoveDirection::Right,
                    KeyInput::Char('w') => MoveDirection::WordForward,
                    KeyInput::Char('b') => MoveDirection::WordBackward,
                    KeyInput::Char('e') => MoveDirection::WordEnd,
                    KeyInput::Char('E') => MoveDirection::WordEndBig,
                    KeyInput::Char('W') => MoveDirection::WordForwardBig,
                    KeyInput::Char('B') => MoveDirection::WordBackwardBig,
                    KeyInput::Char('$') => MoveDirection::LineEnd,
                    KeyInput::Char('0') => MoveDirection::LineStart,
                    KeyInput::Char('^') => MoveDirection::FirstNonBlank,
                    KeyInput::Char('g') => MoveDirection::DocumentStart,
                    KeyInput::Char('G') => MoveDirection::DocumentEnd,
                    KeyInput::Enter => {
                        return vec![
                            EditorCommand::MoveCursor(MoveDirection::Down, count),
                            EditorCommand::MoveCursor(MoveDirection::LineStart, 1),
                        ];
                    }
                    KeyInput::Up => MoveDirection::Up,
                    KeyInput::Down => MoveDirection::Down,
                    KeyInput::Left => MoveDirection::Left,
                    KeyInput::Right => MoveDirection::Right,
                    KeyInput::Ctrl('d') => MoveDirection::HalfPageDown,
                    KeyInput::Ctrl('u') => MoveDirection::HalfPageUp,
                    KeyInput::Ctrl('f') => MoveDirection::PageDown,
                    KeyInput::Ctrl('b') => MoveDirection::PageUp,
                    _ => MoveDirection::Down,
                };
                cmds.push(EditorCommand::MoveCursor(dir, count));
            }
            _ => {}
        }

        cmds
    }
}
