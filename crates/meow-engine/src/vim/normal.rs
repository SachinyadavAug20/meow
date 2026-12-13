use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};

use super::{PendingKey, VimEngine};
use crate::vim::motions::{normal_count, normal_motions, normal_pending};
use crate::vim::operators::normal_operators;

impl VimEngine {
    /// Normal mode key handling.
    pub(crate) fn normal_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        // Handle pending multi-key sequences.
        if let Some(pending_cmds) = normal_pending(self, key) {
            return pending_cmds;
        }
        // Leader sub-sequence is handled by the leader module.
        if self.pending == PendingKey::Leader {
            return self.leader_key(key);
        }

        // Count accumulation.
        if let Some(count_cmds) = normal_count(self, key) {
            return count_cmds;
        }

        let count = self.count.take().unwrap_or(1);

        // Operator / mutation keys.
        if let Some(op_cmds) = normal_operators(self, key, count) {
            return op_cmds;
        }

        // Motion keys.
        if let Some(motion_cmds) = normal_motions(self, key, count) {
            return motion_cmds;
        }

        // Mode-switching and miscellaneous keys.
        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.operator = None;
                self.count = None;
            }
            KeyInput::Char('i') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Insert;
                cmds.push(EditorCommand::SetMode(Mode::Insert));
            }
            KeyInput::Char('a') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Insert;
                cmds.push(EditorCommand::SetMode(Mode::Insert));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Right, 1));
            }
            KeyInput::Char('I') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Insert;
                cmds.push(EditorCommand::SetMode(Mode::Insert));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
            }
            KeyInput::Char('A') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Insert;
                cmds.push(EditorCommand::SetMode(Mode::Insert));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineEnd, 1));
            }
            KeyInput::Char('o') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Insert;
                cmds.push(EditorCommand::InsertNewline);
                cmds.push(EditorCommand::SetMode(Mode::Insert));
            }
            KeyInput::Char('O') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Insert;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
                cmds.push(EditorCommand::InsertNewline);
                cmds.push(EditorCommand::SetMode(Mode::Insert));
            }
            KeyInput::Char('v') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Visual;
                cmds.push(EditorCommand::SetMode(Mode::Visual));
            }
            KeyInput::Char('V') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::VisualLine;
                cmds.push(EditorCommand::SetMode(Mode::VisualLine));
            }
            KeyInput::Char(':') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Command;
                cmds.push(EditorCommand::SetMode(Mode::Command));
            }
            KeyInput::Char('/') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Search { forward: true };
                cmds.push(EditorCommand::SetMode(Mode::Search { forward: true }));
            }
            KeyInput::Char('?') => {
                self.operator = None;
                self.count = None;
                self.mode = Mode::Search { forward: false };
                cmds.push(EditorCommand::SetMode(Mode::Search { forward: false }));
            }
            KeyInput::Char('n') => {
                self.operator = None;
                self.count = None;
                if let Some((pattern, forward)) = &self.last_search {
                    cmds.push(EditorCommand::SetMode(Mode::Search { forward: *forward }));
                    self.search_buf = pattern.clone();
                }
            }
            KeyInput::Char('N') => {
                self.operator = None;
                self.count = None;
                if let Some((pattern, forward)) = &self.last_search {
                    cmds.push(EditorCommand::SetMode(Mode::Search { forward: !*forward }));
                    self.search_buf = pattern.clone();
                }
            }
            KeyInput::Char('*') => {
                self.operator = None;
                self.count = None;
                // Search word under cursor - simplified
            }
            KeyInput::Char('J') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineEnd, 1));
                cmds.push(EditorCommand::InsertText(" ".to_string()));
            }
            KeyInput::Ctrl('w') => {
                self.operator = None;
                self.count = None;
                // Window switching - simplified
            }
            KeyInput::Space => {
                self.pending = PendingKey::Leader;
            }
            _ => {
                self.operator = None;
                self.count = None;
            }
        }

        cmds
    }
}
