//! Dot-repeat (`.`) for Neovim-compatible command repetition.
//!
//! Records every mutating Normal/Visual action as a `LastChange` — the command
//! keys plus any Insert/Replace text typed until `Esc`, plus the register and
//! count. Pressing `.` replays the `LastChange` inside one atomic
//! [`UndoTransaction`](meow_core::undo::UndoTransaction). `[count].` overrides
//! the original count. Recording is suppressed while replaying `.`.

use meow_core::{EditorCommand, Mode};

use crate::vim::VimEngine;

/// One replayable change: the mutating command(s) plus any insert text that
/// followed before leaving Insert mode.
#[derive(Debug, Clone)]
pub struct LastChange {
    /// The mutating Normal-mode command(s) (e.g. `ChangeMotion`, `DeleteLine`).
    pub commands: Vec<EditorCommand>,
    /// Insert-mode text captured until `Esc` (empty for pure Normal commands).
    pub insert_text: String,
    /// The register used, if any.
    pub register: Option<char>,
    /// The original count, overridden by `[count].`.
    pub count: usize,
    /// Whether the change was linewise (affects paste semantics on replay).
    pub linewise: bool,
}

impl VimEngine {
    /// Begin recording a dot-change. Call before the first mutating command of
    /// a sequence (e.g. before `c<motion>`, `dd`, `x`, `s`).
    pub(crate) fn dot_begin(&mut self) {
        self.dot_recording = true;
        self.dot_commands = Vec::new();
        self.dot_insert_text = String::new();
    }

    /// Record a mutating command during dot recording.
    pub(crate) fn dot_record_cmd(&mut self, cmd: EditorCommand) {
        if self.dot_recording {
            self.dot_commands.push(cmd);
        }
    }

    /// Capture insert-mode text during dot recording.
    pub(crate) fn dot_record_insert(&mut self, text: &str) {
        if self.dot_recording && !text.is_empty() {
            self.dot_insert_text.push_str(text);
        }
    }

    /// Finalize the dot-change on leaving Insert mode. Call from
    /// `SetMode(Mode::Normal)` after `end_insert_session`.
    pub(crate) fn dot_end_insert(&mut self) {
        if !self.dot_recording {
            return;
        }
        self.dot_recording = false;
        if self.dot_commands.is_empty() && self.dot_insert_text.is_empty() {
            // Nothing mutating happened (e.g. `i` then `Esc`).
            return;
        }
        let count = self.count.unwrap_or(1);
        self.dot_change = Some(LastChange {
            commands: std::mem::take(&mut self.dot_commands),
            insert_text: std::mem::take(&mut self.dot_insert_text),
            register: self.pending_register,
            count,
            linewise: false,
        });
    }

    /// Finalize a dot-change for pure Normal-mode operations (no insert text
    /// follows). Call after recording the final command of a Normal-only
    /// mutation like `dw`, `dd`, `x`, `D`, `di"`.
    pub(crate) fn dot_end_normal(&mut self) {
        if !self.dot_recording {
            return;
        }
        self.dot_recording = false;
        if self.dot_commands.is_empty() && self.dot_insert_text.is_empty() {
            return;
        }
        let count = self.count.unwrap_or(1);
        self.dot_change = Some(LastChange {
            commands: std::mem::take(&mut self.dot_commands),
            insert_text: std::mem::take(&mut self.dot_insert_text),
            register: self.pending_register,
            count,
            linewise: false,
        });
    }

    /// Replay the last change via `.` (or `[count].`). Wraps the replay in one
    /// `UndoTransaction`. Returns the editor commands to execute.
    pub(crate) fn dot_repeat(&mut self, override_count: Option<usize>) -> Vec<EditorCommand> {
        if self.dot_recording {
            // Suppress recording while replaying `.`.
            return Vec::new();
        }
        let mut last = match self.dot_change.clone() {
            Some(lc) => lc,
            None => return Vec::new(),
        };
        if let Some(c) = override_count {
            last.count = c;
        }

        let mut cmds: Vec<EditorCommand> = Vec::new();
        // Begin an undo transaction so the whole `.` replay is one atomic step.
        cmds.push(EditorCommand::BeginUndoTransaction);
        // Replay the mutating commands.
        for cmd in last.commands.iter() {
            cmds.push(cmd.clone());
        }
        // Replay captured insert text: begin insert, insert text, end insert.
        if !last.insert_text.is_empty() {
            cmds.push(EditorCommand::SetMode(Mode::Insert));
            cmds.push(EditorCommand::InsertText(last.insert_text.clone()));
            cmds.push(EditorCommand::SetMode(Mode::Normal));
        }
        // Commit the transaction.
        cmds.push(EditorCommand::EndUndoTransaction);
        cmds
    }
}
