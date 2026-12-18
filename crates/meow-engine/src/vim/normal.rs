use meow_core::{EditorCommand, KeyInput, Mode};

use super::{PendingKey, VimEngine};
use crate::vim::count::normal_count;
use crate::vim::motions::normal_motions;
use crate::vim::motions_pending::normal_pending;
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
        // Ctrl-o from Insert mode: execute one Normal command, then return to Insert.
        if self.pending_insert_return {
            self.pending_insert_return = false;
            let inner = self.normal_dispatch(key);
            cmds.extend(inner);
            cmds.push(EditorCommand::SetMode(Mode::Insert));
            return cmds;
        }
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
        if self.pending == PendingKey::LeaderB {
            return self.leader_b_key(key);
        }
        if self.pending == PendingKey::LeaderT {
            return self.leader_t_key(key);
        }
        // Count accumulation.
        if let Some(count_cmds) = normal_count(self, key) {
            return count_cmds;
        }
        // Operator / mutation keys. `self.count` holds the accumulated prefix
        // (set by `normal_count`) and is consumed by the completed operation.
        if let Some(op_cmds) = normal_operators(self, key) {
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
        // If an operator is pending (e.g. `d` in `df)`), it is captured so the
        // find resolves into an operator+motion operation.
        match key {
            KeyInput::Char('f') => {
                self.pending = PendingKey::Find {
                    forward: true,
                    till: false,
                    operator: self.operator.take(),
                };
                return Vec::new();
            }
            KeyInput::Char('F') => {
                self.pending = PendingKey::Find {
                    forward: false,
                    till: false,
                    operator: self.operator.take(),
                };
                return Vec::new();
            }
            KeyInput::Char('t') => {
                self.pending = PendingKey::Find {
                    forward: true,
                    till: true,
                    operator: self.operator.take(),
                };
                return Vec::new();
            }
            KeyInput::Char('T') => {
                self.pending = PendingKey::Find {
                    forward: false,
                    till: true,
                    operator: self.operator.take(),
                };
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
        if let Some(motion_cmds) = normal_motions(self, key) {
            return motion_cmds;
        }

        // `z` starts a viewport-scroll pending sequence (zz, zt, zb, etc.).
        // `Z` starts a save/quit pending sequence (ZZ, ZQ).
        match key {
            KeyInput::Char('z') => {
                self.pending = PendingKey::Z;
                return Vec::new();
            }
            KeyInput::Char('Z') => {
                self.pending = PendingKey::BigZ;
                return Vec::new();
            }
            _ => {}
        }

        // Scroll / jump-list motions.
        if let Some(scroll_cmds) = self.scroll_motion(key) {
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
        if let Some(misc_cmds) = normal_misc_keys(self, key) {
            return misc_cmds;
        }

        cmds
    }
}
