use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};

use super::{PendingKey, VimEngine};
use crate::vim::motions::{normal_count, normal_motions, normal_pending};
use crate::vim::operators::normal_operators;

impl VimEngine {
    /// Normal mode key handling (with macro recording support).
    pub(crate) fn normal_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        if self.recording_macro.is_some() && matches!(key, KeyInput::Char('q')) {
            return self.macro_record(key);
        }
        // Buffer the key for macro replay, then dispatch normally.
        if self.recording_macro.is_some() {
            self.macro_buffer.push(key.clone());
        }
        self.normal_dispatch(key)
    }

    /// Core normal-mode dispatch (no macro recording logic).
    pub(crate) fn normal_dispatch(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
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

        // Text-object pending: `d`/`c`/`y` followed by `i`/`a` waits for a target char.
        if self.operator.is_some() {
            match key {
                KeyInput::Char('i') => {
                    self.pending = PendingKey::TextObject { inner: true };
                    self.count = None;
                    return Vec::new();
                }
                KeyInput::Char('a') => {
                    self.pending = PendingKey::TextObject { inner: false };
                    self.count = None;
                    return Vec::new();
                }
                _ => {}
            }
        }

        // Find pending: `f`/`F`/`t`/`T` wait for a target char (repeatable with `;`/` ,`).
        match key {
            KeyInput::Char('f') => {
                self.pending = PendingKey::Find {
                    forward: true,
                    till: false,
                };
                self.count = Some(count);
                return Vec::new();
            }
            KeyInput::Char('F') => {
                self.pending = PendingKey::Find {
                    forward: false,
                    till: false,
                };
                self.count = Some(count);
                return Vec::new();
            }
            KeyInput::Char('t') => {
                self.pending = PendingKey::Find {
                    forward: true,
                    till: true,
                };
                self.count = Some(count);
                return Vec::new();
            }
            KeyInput::Char('T') => {
                self.pending = PendingKey::Find {
                    forward: false,
                    till: true,
                };
                self.count = Some(count);
                return Vec::new();
            }
            _ => {}
        }

        // Motion keys.
        if let Some(motion_cmds) = normal_motions(self, key, count) {
            return motion_cmds;
        }

        // Scroll / jump-list motions.
        if let Some(scroll_cmds) = self.scroll_motion(key, count) {
            return scroll_cmds;
        }
        if let Some(jump_cmds) = self.jumplist_motion(key) {
            return jump_cmds;
        }

        // Register prefix: '"' waits for a register name.
        if matches!(key, KeyInput::Char('"')) {
            self.operator = None;
            self.count = None;
            self.pending = PendingKey::Register;
            return Vec::new();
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
            KeyInput::Ctrl('a') => {
                self.operator = None;
                let count = self.count.take().unwrap_or(1);
                cmds.push(EditorCommand::IncNumber { count });
            }
            KeyInput::Ctrl('x') => {
                self.operator = None;
                let count = self.count.take().unwrap_or(1);
                cmds.push(EditorCommand::DecNumber { count });
            }
            KeyInput::Space => {
                self.pending = PendingKey::Leader;
            }
            KeyInput::Char(';') => {
                self.operator = None;
                self.count = None;
                if let Some((forward, till, ch)) = self.last_find {
                    cmds.push(EditorCommand::FindChar {
                        forward,
                        till,
                        ch,
                        count: 1,
                    });
                }
            }
            KeyInput::Char(',') => {
                self.operator = None;
                self.count = None;
                if let Some((forward, till, ch)) = self.last_find {
                    cmds.push(EditorCommand::FindChar {
                        forward: !forward,
                        till,
                        ch,
                        count: 1,
                    });
                }
            }
            KeyInput::Char('q') => {
                self.operator = None;
                self.count = None;
                self.pending = PendingKey::MacroRecord(' ');
                return Vec::new();
            }
            KeyInput::Char('@') => {
                self.operator = None;
                self.count = None;
                if let Some(reg) = self.last_macro {
                    return self.macro_replay(reg);
                }
                self.pending = PendingKey::MacroPlay;
                return Vec::new();
            }
            KeyInput::Char('m') => {
                self.operator = None;
                self.count = None;
                self.pending = PendingKey::MarkSet;
                return Vec::new();
            }
            KeyInput::Char('`') | KeyInput::Char('\'') => {
                self.operator = None;
                self.count = None;
                self.pending = PendingKey::MarkJump;
                return Vec::new();
            }
            _ => {
                self.operator = None;
                self.count = None;
            }
        }

        cmds
    }
}
