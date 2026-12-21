//! Save-As dialog text input handling.
//!
//! Routes keyboard events (printable chars, Backspace, Delete, Left/Right,
//! Home/End, Enter, Esc) to the Save-As path input while the dialog is open,
//! so the Vim engine never sees them. Kept separate from `view_input.rs` to
//! stay under the 300 LOC cap.

use crate::view::EditorView;
use gpui::Context;
use meow_engine::session::SessionOutcome;
use meow_engine::session_dialog::ConfirmDialog;
use std::path::PathBuf;

impl EditorView {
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
            "Enter" => {
                let path = PathBuf::from(input.clone());
                self.session.dialog_cancel();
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
            "Escape" => {
                self.session.dialog_cancel();
                cx.notify();
                true
            }
            "Backspace" => {
                if *cursor > 0 && !input.is_empty() {
                    *cursor -= 1;
                    input.remove(*cursor);
                }
                cx.notify();
                true
            }
            "Delete" => {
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
            "Left" => {
                *cursor = cursor.saturating_sub(1);
                cx.notify();
                true
            }
            "Right" => {
                *cursor = (*cursor + 1).min(input.chars().count());
                cx.notify();
                true
            }
            "Home" => {
                *cursor = 0;
                cx.notify();
                true
            }
            "End" => {
                *cursor = input.chars().count();
                cx.notify();
                true
            }
            ch if !ch.is_empty() && !ch.starts_with(char::is_whitespace) => {
                let ch = match ch.chars().next() {
                    Some(c) => c,
                    None => return false,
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
