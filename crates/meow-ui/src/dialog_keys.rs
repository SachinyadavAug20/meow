//! Confirmation dialog key handling.
//!
//! Routes Enter / Esc / s / d / r / k keys to dialog actions while a
//! confirmation dialog is open, so the Vim engine never sees them.
//! Kept separate from `view_input.rs` to stay under the 300 LOC cap.

use crate::view::EditorView;
use gpui::Context;
use meow_engine::session::SessionOutcome;

impl EditorView {
    /// Handle `Enter`/`Esc`/`s`/`d`/`r`/`k` in confirmation dialogs.
    /// Returns `true` if the key was consumed.
    pub(crate) fn handle_confirm_dialog_key(
        &mut self,
        key: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &key.keystroke;
        let ch = keystroke.key.as_str();
        let ctrl = keystroke.modifiers.control;
        if keystroke.key == "enter" {
            if let Some(
                meow_engine::session_dialog::ConfirmDialog::UnsavedSingle { .. }
                | meow_engine::session_dialog::ConfirmDialog::UnsavedMulti { .. },
            ) = self.session.dialog_state.dialog.clone()
                && let Some(pending) = self.session.dialog_save()
            {
                let mut outcome = SessionOutcome::default();
                self.session.execute_pending(pending, &mut outcome);
                if outcome.quit {
                    cx.quit();
                }
            }
            cx.notify();
            return true;
        }
        if keystroke.key == "escape" {
            self.session.dialog_cancel();
            cx.notify();
            return true;
        }
        if ch == "s" && !ctrl {
            if let Some(dlg) = self.session.dialog_state.dialog.clone() {
                match dlg {
                    meow_engine::session_dialog::ConfirmDialog::UnsavedSingle { .. }
                    | meow_engine::session_dialog::ConfirmDialog::UnsavedMulti { .. } => {
                        if let Some(pending) = self.session.dialog_save() {
                            let switch_root = match &pending {
                                meow_engine::session_dialog::PendingAction::SwitchWorkspace {
                                    root,
                                } => Some(root.clone()),
                                _ => None,
                            };
                            let mut outcome = SessionOutcome::default();
                            self.session.execute_pending(pending, &mut outcome);
                            if let Some(root) = switch_root {
                                self.apply_workspace_root(&root, cx);
                            }
                            if outcome.quit {
                                cx.quit();
                            }
                        }
                    }
                    meow_engine::session_dialog::ConfirmDialog::ExternalConflict { .. } => {
                        if let Some(pending) = self.session.dialog_external_conflict_save_as() {
                            self.session
                                .execute_pending(pending, &mut SessionOutcome::default());
                        }
                    }
                    _ => {}
                }
            }
            cx.notify();
            return true;
        }
        if ch == "d" && !ctrl {
            if let Some(
                meow_engine::session_dialog::ConfirmDialog::UnsavedSingle { .. }
                | meow_engine::session_dialog::ConfirmDialog::UnsavedMulti { .. },
            ) = self.session.dialog_state.dialog.clone()
                && let Some(pending) = self.session.dialog_dont_save()
            {
                let switch_root = match &pending {
                    meow_engine::session_dialog::PendingAction::SwitchWorkspace { root } => {
                        Some(root.clone())
                    }
                    _ => None,
                };
                let mut outcome = SessionOutcome::default();
                self.session.execute_pending(pending, &mut outcome);
                if let Some(root) = switch_root {
                    self.apply_workspace_root(&root, cx);
                }
                if outcome.quit {
                    cx.quit();
                }
            }
            cx.notify();
            return true;
        }
        if ch == "r" && !ctrl {
            if let Some(meow_engine::session_dialog::ConfirmDialog::ExternalConflict { .. }) =
                self.session.dialog_state.dialog.clone()
                && let Some(pending) = self.session.dialog_external_conflict_reload()
            {
                self.session
                    .execute_pending(pending, &mut SessionOutcome::default());
            }
            cx.notify();
            return true;
        }
        if ch == "k" && !ctrl {
            if let Some(meow_engine::session_dialog::ConfirmDialog::ExternalConflict { .. }) =
                self.session.dialog_state.dialog.clone()
                && let Some(pending) = self.session.dialog_external_conflict_keep()
            {
                self.session
                    .execute_pending(pending, &mut SessionOutcome::default());
            }
            cx.notify();
            return true;
        }
        false
    }
}
