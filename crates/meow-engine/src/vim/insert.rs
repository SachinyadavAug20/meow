use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};

impl VimEngine {
    /// Insert mode key handling.
    pub(crate) fn insert_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') | KeyInput::Ctrl('c') => {
                self.operator = None;
                self.count = None;
                // Clamp cursor back 1 col on exit (handled in apply_command).
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Enter => {
                // Smart auto-indent: match previous line's leading whitespace.
                cmds.push(EditorCommand::InsertNewlineAutoIndent);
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
                self.dot_record_insert(&c.to_string());
            }
            KeyInput::Ctrl('w') => {
                // Delete word before cursor.
                cmds.push(EditorCommand::DeleteWordBackward);
            }
            KeyInput::Ctrl('u') => {
                // Delete to line start.
                cmds.push(EditorCommand::DeleteToLineStart);
            }
            KeyInput::Ctrl('h') => {
                // Delete character backward (backspace).
                cmds.push(EditorCommand::DeleteBackward);
            }
            KeyInput::Ctrl('t') => {
                // Indent current line.
                cmds.push(EditorCommand::IndentLine);
            }
            KeyInput::Ctrl('d') => {
                // Dedent current line.
                cmds.push(EditorCommand::DedentLine);
            }
            KeyInput::Ctrl('o') => {
                // Execute one Normal-mode command, then return to Insert mode.
                self.pending_insert_return = true;
                self.mode = Mode::Normal;
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Home => {
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
            }
            KeyInput::End => {
                // In insert mode the beam may sit one-past-the-last-char (col == line_len).
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineEnd, 1));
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
