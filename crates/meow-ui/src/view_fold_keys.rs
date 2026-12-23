//! Vim `z` fold keybindings for Normal mode.
//!
//! Handles `za` (toggle), `zc` (close), `zo` (open), `zM` (close all),
//! `zR` (open all). Scroll commands (`zz`/`zt`/`zb`) fall through to the vim
//! engine.

use crate::view::EditorView;
use gpui::Context;
use meow_engine::vim::PendingKey;

impl EditorView {
    /// Handle Vim `z` pending sequences after `z` was pressed.
    ///
    /// Fold commands (`za`/`zc`/`zo`/`zM`/`zR`) are consumed here. Scroll
    /// commands (`zz`/`zt`/`zb`) return `false` so the vim engine handles them.
    pub(crate) fn handle_z_pending(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.session.vim.pending != PendingKey::Z {
            return false;
        }
        let key = keystroke.key.as_str();
        let is_fold = matches!(key, "a" | "c" | "o" | "M" | "R");
        if !is_fold {
            return false;
        }
        self.handle_fold_keys(keystroke, cx)
    }

    /// Handle Vim `z` fold commands in Normal mode:
    /// `za` toggle, `zc` close, `zo` open, `zM` close all, `zR` open all.
    ///
    /// Caller must first check `self.session.vim.pending == PendingKey::Z`.
    /// Returns `true` if a fold command was consumed.
    pub(crate) fn handle_fold_keys(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        if self.session.vim.pending != PendingKey::Z {
            return false;
        }
        self.session.vim.pending = PendingKey::None;

        let Some(buf) = self.session.workspace.active_buffer() else {
            return false;
        };
        let cursor_line = buf.cursor_position().line;

        // Compute (or reuse cached) fold ranges for the active buffer.
        let buffer_id = buf.id.0 as usize;
        let ranges = {
            let cached = self.folds.ranges_for(buffer_id).cloned();
            match cached {
                Some(r) => r,
                None => {
                    let line_strings: Vec<String> = (0..buf.line_count())
                        .filter_map(|i| buf.line_str(i))
                        .collect();
                    let line_refs: Vec<&str> = line_strings.iter().map(|s| s.as_str()).collect();
                    let computed = meow_core::folds::compute_fold_ranges(&line_refs);
                    self.folds.set_ranges(buffer_id, computed.clone());
                    computed
                }
            }
        };
        let fold_state = self.folds.state_for(buffer_id);

        let consumed = match key {
            "a" => fold_state.toggle_at(cursor_line, &ranges),
            "c" => fold_state.collapse_at(cursor_line, &ranges),
            "o" => fold_state.expand_at(cursor_line, &ranges),
            "M" => {
                fold_state.collapse_all(&ranges);
                true
            }
            "R" => {
                fold_state.expand_all();
                true
            }
            _ => false,
        };
        if consumed {
            cx.notify();
        }
        consumed
    }
}
