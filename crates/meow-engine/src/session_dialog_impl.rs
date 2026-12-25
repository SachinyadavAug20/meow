//! EditorSession dialog-handling methods, split out of `session_dialog.rs`
//! to stay under the 300 LOC cap.

use crate::session::{EditorSession, SessionOutcome};
use meow_core::BufferId;
use std::path::PathBuf;

impl EditorSession {
    /// Number of dirty buffers.
    pub fn dirty_buffer_indices(&self) -> Vec<usize> {
        self.workspace
            .buffers
            .iter()
            .enumerate()
            .filter(|(_, b)| b.dirty)
            .map(|(i, _)| i)
            .collect()
    }
    /// Find a mutable buffer by id.
    fn buffer_by_id(&mut self, id: BufferId) -> Option<&mut meow_core::Buffer> {
        self.workspace.buffers.iter_mut().find(|b| b.id == id)
    }
    /// Returns `Some(dialog)` if a confirmation dialog is currently open.
    pub fn dialog(&self) -> Option<&crate::session_dialog::ConfirmDialog> {
        self.dialog_state.dialog.as_ref()
    }
    /// Returns true if any dialog is open.
    pub fn is_dialog_open(&self) -> bool {
        self.dialog_state.is_open()
    }
    /// Close a dialog without executing its pending action.
    pub fn dialog_cancel(&mut self) {
        self.dialog_state.dialog = None;
    }
    fn finish_pending(&mut self) -> Option<crate::session_dialog::PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(crate::session_dialog::ConfirmDialog::UnsavedSingle { pending, .. })
            | Some(crate::session_dialog::ConfirmDialog::UnsavedMulti { pending, .. }) => {
                Some(pending)
            }
            Some(crate::session_dialog::ConfirmDialog::ExternalConflict { .. })
            | Some(crate::session_dialog::ConfirmDialog::SaveAs { .. }) => None,
            None => None,
        }
    }
    /// Button handler: Save (or Save All). Writes dirty buffers, returns pending action.
    pub fn dialog_save(&mut self) -> Option<crate::session_dialog::PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(crate::session_dialog::ConfirmDialog::UnsavedSingle {
                buffer_id,
                pending,
                ..
            }) => {
                if let Some(buf) = self.buffer_by_id(buffer_id) {
                    let _ = buf.save();
                }
                Some(pending)
            }
            Some(crate::session_dialog::ConfirmDialog::UnsavedMulti {
                buffers, pending, ..
            }) => {
                let ids: Vec<BufferId> = buffers.iter().map(|(id, _, _)| *id).collect();
                for id in ids {
                    if let Some(buf) = self.buffer_by_id(id) {
                        let _ = buf.save();
                    }
                }
                Some(pending)
            }
            other => {
                self.dialog_state.dialog = other;
                None
            }
        }
    }
    /// Button handler: Don't Save / Discard All.
    pub fn dialog_dont_save(&mut self) -> Option<crate::session_dialog::PendingAction> {
        self.finish_pending()
    }
    /// Execute pending action after dialog result is known.
    pub fn execute_pending(
        &mut self,
        pending: crate::session_dialog::PendingAction,
        outcome: &mut SessionOutcome,
    ) {
        match pending {
            crate::session_dialog::PendingAction::CloseTab(id) => {
                if let Some(idx) = self.workspace.buffers.iter().position(|b| b.id == id) {
                    let _ = self.workspace.close_buffer_at(idx);
                }
            }
            crate::session_dialog::PendingAction::CloseOtherTabs(_id) => {
                let active = self.workspace.active_buffer;
                let mut closed_any = false;
                for i in (0..self.workspace.buffers.len()).rev() {
                    if i == active {
                        continue;
                    }
                    if self.workspace.buffers[i].dirty {
                        continue;
                    }
                    self.workspace.buffers.remove(i);
                    closed_any = true;
                }
                if closed_any && active >= self.workspace.buffers.len() {
                    self.workspace.active_buffer = self.workspace.buffers.len().saturating_sub(1);
                }
            }
            crate::session_dialog::PendingAction::QuitApp => {
                outcome.quit = true;
            }
            crate::session_dialog::PendingAction::SwitchWorkspace { .. } => {
                // Handled by the UI layer (EditorView::apply_workspace_root)
                // after the dialog is dismissed.
            }
        }
    }
    /// Button handler: Save As. Write buffer to path, return after_save action.
    pub fn dialog_save_as(
        &mut self,
        path: PathBuf,
    ) -> Option<crate::session_dialog::PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(crate::session_dialog::ConfirmDialog::SaveAs {
                buffer_id,
                after_save,
                ..
            }) => {
                if let Some(buf) = self.buffer_by_id(buffer_id) {
                    match buf.save_as(path.clone()) {
                        Ok(()) => {}
                        Err(_) => {
                            // Write failed: re-open dialog with error
                            self.dialog_state.dialog =
                                Some(crate::session_dialog::ConfirmDialog::SaveAs {
                                    buffer_id,
                                    input: String::new(),
                                    cursor: 0,
                                    error: Some("save failed".to_string()),
                                    after_save,
                                });
                        }
                    }
                }
                None
            }
            _ => None,
        }
    }
    /// Button handler: External conflict - Save As. Transitions to SaveAs dialog.
    pub fn dialog_external_conflict_save_as(
        &mut self,
    ) -> Option<crate::session_dialog::PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(crate::session_dialog::ConfirmDialog::ExternalConflict { buffer_id, .. }) => {
                if let Some(buf) = self.buffer_by_id(buffer_id) {
                    let input = buf
                        .path
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let cursor = input.chars().count();
                    self.dialog_state.dialog = Some(crate::session_dialog::ConfirmDialog::SaveAs {
                        buffer_id,
                        input,
                        cursor,
                        error: None,
                        after_save: None,
                    });
                } else {
                    self.dialog_state.dialog =
                        Some(crate::session_dialog::ConfirmDialog::ExternalConflict {
                            buffer_id,
                            filename: String::new(),
                            focused_btn: crate::session_dialog::btn::RELOAD,
                        });
                }
                None
            }
            _ => None,
        }
    }
    /// Button handler: External conflict -> Reload from disk.
    pub fn dialog_external_conflict_reload(
        &mut self,
    ) -> Option<crate::session_dialog::PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(crate::session_dialog::ConfirmDialog::ExternalConflict { buffer_id, .. }) => {
                // Reload handled by the UI layer.
                let _ = buffer_id;
                None
            }
            _ => None,
        }
    }
    /// Button handler: External conflict -> Keep my changes.
    pub fn dialog_external_conflict_keep(
        &mut self,
    ) -> Option<crate::session_dialog::PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(crate::session_dialog::ConfirmDialog::ExternalConflict { .. }) => None,
            _ => None,
        }
    }
}
