//! Save-As dialog text input handling.
//!
//! Routes keyboard events (printable chars, Backspace, Delete, Left/Right,
//! Home/End, Enter, Esc) to the Save-As path input while the dialog is open,
//! so the Vim engine never sees them. Kept separate from `view_input.rs` to
//! stay under the 300 LOC cap.

use crate::luna::input_editing::{delete_word_backward, paste_into, read_clipboard_string};
use crate::view::EditorView;
use gpui::Context;
use meow_engine::session::SessionOutcome;
use meow_engine::session_dialog::ConfirmDialog;
use std::path::PathBuf;

impl EditorView {
    /// Edit the Save-As dialog's path input using a full keystroke (prefers
    /// `key_char`, rejects Ctrl/Alt chords and special multi-char key names).
    pub(crate) fn handle_save_as_keystroke(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        if matches!(
            key,
            "enter" | "escape" | "backspace" | "delete" | "left" | "right" | "home" | "end"
        ) {
            return self.handle_save_as_input(key, cx);
        }
        // Ctrl+Backspace / Alt+Backspace -> delete previous word (UTF-8 safe).
        if (keystroke.modifiers.control || keystroke.modifiers.alt) && key == "backspace" {
            return self.handle_save_as_input("ctrl_backspace", cx);
        }
        // Ctrl+V -> paste from clipboard, stripping embedded newlines.
        if (keystroke.modifiers.control || keystroke.modifiers.platform)
            && !keystroke.modifiers.alt
            && key.eq_ignore_ascii_case("v")
        {
            let clipboard = read_clipboard_string(cx);
            let changed =
                if let Some(meow_engine::session_dialog::ConfirmDialog::SaveAs { input, .. }) =
                    self.session.dialog_state.dialog.as_mut()
                {
                    paste_into(input, clipboard, false)
                } else {
                    false
                };
            if changed {
                cx.notify();
            }
            return true;
        }
        if keystroke.modifiers.control || keystroke.modifiers.alt {
            return false;
        }
        let text = keystroke
            .key_char
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| (key == "space").then_some(" "))
            .or_else(|| (key.chars().count() == 1).then_some(key));
        let Some(t) = text else {
            return false;
        };
        let mut consumed = false;
        for c in t.chars().filter(|c| !c.is_control()) {
            let mut s = [0u8; 4];
            consumed |= self.handle_save_as_input(c.encode_utf8(&mut s), cx);
        }
        consumed
    }

    /// Edit the Save-As dialog's path input: printable chars, Backspace,
    /// Delete, Left/Right, Home/End, Enter, Esc. Returns `true` if the key
    /// was consumed (so the Vim engine never sees it).
    pub(crate) fn handle_save_as_input(&mut self, key_str: &str, cx: &mut Context<Self>) -> bool {
        let Some(dlg) = self.session.dialog_state.dialog.as_mut() else {
            return false;
        };
        let ConfirmDialog::SaveAs {
            input,
            cursor,
            error,
            ..
        } = dlg
        else {
            return false;
        };
        *error = None;
        match key_str {
            "enter" => {
                let path = PathBuf::from(input.clone());
                // dialog_save_as consumes the dialog with .take() — do NOT
                // call dialog_cancel() first or the dialog is already gone.
                if let Some(pending) = self.session.dialog_save_as(path) {
                    let mut outcome = SessionOutcome::default();
                    self.session.execute_pending(pending, &mut outcome);
                    if outcome.quit {
                        cx.quit();
                    }
                }
                cx.notify();
                true
            }
            "escape" => {
                self.session.dialog_cancel();
                cx.notify();
                true
            }
            "ctrl_backspace" => {
                if delete_word_backward(input) {
                    // Re-clamp the cursor to the shortened buffer.
                    *cursor = (*cursor).min(input.chars().count());
                }
                cx.notify();
                true
            }
            "backspace" => {
                if *cursor > 0 && !input.is_empty() {
                    *cursor -= 1;
                    // cursor is a char index; convert to byte index for remove().
                    if let Some(byte_idx) = input.char_indices().nth(*cursor).map(|(b, _)| b) {
                        input.remove(byte_idx);
                    }
                }
                cx.notify();
                true
            }
            "delete" => {
                let char_count = input.chars().count();
                if *cursor < char_count {
                    let byte_pos = input
                        .char_indices()
                        .nth(*cursor)
                        .map(|(b, _)| b)
                        .unwrap_or(0);
                    input.remove(byte_pos);
                }
                cx.notify();
                true
            }
            "left" => {
                *cursor = cursor.saturating_sub(1);
                cx.notify();
                true
            }
            "right" => {
                *cursor = (*cursor + 1).min(input.chars().count());
                cx.notify();
                true
            }
            "home" => {
                *cursor = 0;
                cx.notify();
                true
            }
            "end" => {
                *cursor = input.chars().count();
                cx.notify();
                true
            }
            ch if ch.chars().count() == 1 && !ch.chars().any(char::is_control) => {
                let Some(ch) = ch.chars().next() else {
                    return false;
                };
                let byte_pos = input
                    .char_indices()
                    .nth(*cursor)
                    .map(|(b, _)| b)
                    .unwrap_or(input.len());
                input.insert(byte_pos, ch);
                *cursor += 1;
                cx.notify();
                true
            }
            _ => false,
        }
    }
}
