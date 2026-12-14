use meow_core::{EditorCommand, KeyInput};

use super::{PendingKey, VimEngine};
use crate::vim::motions::{normal_count, normal_motions, normal_pending};
use crate::vim::normal_keys::normal_misc_keys;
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
        if self.pending == PendingKey::LeaderF {
            return self.leader_f_key(key);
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

        // `Ctrl+f` opens the file explorer and `Ctrl+g` opens live grep. These
        // take precedence over the `PageDown` motion mapping.
        match key {
            KeyInput::Ctrl('f') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::FileExplorer));
                return cmds;
            }
            KeyInput::Ctrl('g') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::LiveGrep));
                return cmds;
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
        if let Some(misc_cmds) = normal_misc_keys(self, key, count) {
            return misc_cmds;
        }

        cmds
    }
}
