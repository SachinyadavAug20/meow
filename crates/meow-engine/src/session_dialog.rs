//! Dialog state machine for unsaved-changes confirmation, Save-As, and external file conflicts.
//! Kept in meow-engine (pure state, no gpui) so the UI layer can render dialogs.
use crate::session::{EditorSession, SessionOutcome};
use meow_core::BufferId;
use std::path::PathBuf;
/// The action pending while a dialog is open. Executed or discarded after button pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingAction {
    /// Close only this buffer tab.
    CloseTab(BufferId),
    /// Close every tab except this one.
    CloseOtherTabs(BufferId),
    /// Quit the application.
    QuitApp,
    /// Switch the workspace root to the given path (after dirty-buffer check).
    SwitchWorkspace { root: PathBuf },
}
/// One open confirmation dialog. UI renders this; EditorSession methods drive it.
#[derive(Debug, Clone)]
pub enum ConfirmDialog {
    /// One dirty buffer: "Do you want to save changes to X?"
    UnsavedSingle {
        buffer_id: BufferId,
        filename: String,
        rel_path: Option<String>,
        pending: PendingAction,
        /// 0 = Save, 1 = Don't Save, 2 = Cancel.
        focused_btn: usize,
    },
    /// Several dirty buffers: "N files have unsaved changes: ..."
    UnsavedMulti {
        buffers: Vec<(BufferId, String, Option<String>)>,
        pending: PendingAction,
        /// 0 = Save All, 1 = Discard All, 2 = Cancel.
        focused_btn: usize,
    },
    /// External conflict: buffer dirty and file changed on disk.
    ExternalConflict {
        buffer_id: BufferId,
        filename: String,
        /// 0 = Reload from Disk, 1 = Keep My Changes, 2 = Save As...
        focused_btn: usize,
    },
    /// Save-As text input.
    SaveAs {
        buffer_id: BufferId,
        input: String,
        cursor: usize,
        error: Option<String>,
        after_save: Option<PendingAction>,
    },
}
/// Dialog state stored on the session.
#[derive(Debug, Clone, Default)]
pub struct DialogState {
    pub dialog: Option<ConfirmDialog>,
}
impl DialogState {
    pub fn is_open(&self) -> bool {
        self.dialog.is_some()
    }
}
/// Index of each button role within a dialog row.
pub mod btn {
    pub const SAVE: usize = 0;
    pub const DONT_SAVE: usize = 1;
    pub const CANCEL: usize = 2;
    pub const DISCARD_ALL: usize = 1;
    pub const RELOAD: usize = 0;
    pub const KEEP: usize = 1;
    pub const SAVE_AS: usize = 2;
}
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
    pub fn dialog(&self) -> Option<&ConfirmDialog> {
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
    fn finish_pending(&mut self) -> Option<PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(ConfirmDialog::UnsavedSingle { pending, .. })
            | Some(ConfirmDialog::UnsavedMulti { pending, .. }) => Some(pending),
            Some(ConfirmDialog::ExternalConflict { .. }) | Some(ConfirmDialog::SaveAs { .. }) => {
                None
            }
            None => None,
        }
    }
    /// Button handler: Save (or Save All). Writes dirty buffers, returns pending action.
    pub fn dialog_save(&mut self) -> Option<PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(ConfirmDialog::UnsavedSingle {
                buffer_id, pending, ..
            }) => {
                if let Some(buf) = self.buffer_by_id(buffer_id) {
                    let _ = buf.save();
                }
                Some(pending)
            }
            Some(ConfirmDialog::UnsavedMulti {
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
    pub fn dialog_dont_save(&mut self) -> Option<PendingAction> {
        self.finish_pending()
    }
    /// Execute pending action after dialog result is known.
    pub fn execute_pending(&mut self, pending: PendingAction, outcome: &mut SessionOutcome) {
        match pending {
            PendingAction::CloseTab(id) => {
                if let Some(idx) = self.workspace.buffers.iter().position(|b| b.id == id) {
                    let _ = self.workspace.close_buffer_at(idx);
                }
            }
            PendingAction::CloseOtherTabs(_id) => {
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
            PendingAction::QuitApp => {
                outcome.quit = true;
            }
            PendingAction::SwitchWorkspace { .. } => {
                // Handled by the UI layer (EditorView::apply_workspace_root)
                // after the dialog is dismissed.
            }
        }
    }
    /// Button handler: Save As. Write buffer to path, return after_save action.
    pub fn dialog_save_as(&mut self, path: PathBuf) -> Option<PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(ConfirmDialog::SaveAs {
                buffer_id,
                after_save,
                ..
            }) => {
                if let Some(buf) = self.buffer_by_id(buffer_id) {
                    match buf.save_as(path.clone()) {
                        Ok(()) => {}
                        Err(_) => {
                            // Write failed: re-open dialog with error
                            self.dialog_state.dialog = Some(ConfirmDialog::SaveAs {
                                buffer_id,
                                input: path.to_string_lossy().to_string(),
                                cursor: 0,
                                error: Some("Failed to write file".to_string()),
                                after_save,
                            });
                            return None;
                        }
                    }
                }
                after_save
            }
            other => {
                self.dialog_state.dialog = other;
                None
            }
        }
    }
    /// Button handler: External conflict - Reload from Disk.
    pub fn dialog_external_conflict_reload(&mut self) -> Option<PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(ConfirmDialog::ExternalConflict { buffer_id, .. }) => {
                if let Some(buf) = self.buffer_by_id(buffer_id)
                    && let Some(path) = buf.path.clone()
                {
                    match meow_core::Buffer::from_file(&path) {
                        Ok(new_buf) => {
                            *buf = new_buf;
                            buf.dirty = false;
                            buf.saved_revision = buf.revision;
                        }
                        Err(_) => {
                            // Reload failed: re-open dialog
                            self.dialog_state.dialog = Some(ConfirmDialog::ExternalConflict {
                                buffer_id,
                                filename: buf.title().to_string(),
                                focused_btn: btn::RELOAD,
                            });
                            return None;
                        }
                    }
                }
                None
            }
            other => {
                self.dialog_state.dialog = other;
                None
            }
        }
    }
    /// Button handler: External conflict - Keep My Changes.
    pub fn dialog_external_conflict_keep(&mut self) -> Option<PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(ConfirmDialog::ExternalConflict { buffer_id, .. }) => {
                if let Some(buf) = self.buffer_by_id(buffer_id)
                    && let Some(path) = buf.path.clone()
                    && let Ok(metadata) = std::fs::metadata(&path)
                    && let Ok(mtime) = metadata.modified()
                {
                    // Update baseline by re-reading from disk
                    if let Ok(_new_buf) = meow_core::Buffer::from_file(&path) {
                        // Keep dirty state but update revision baseline
                        buf.saved_revision = buf.revision;
                        // Store mtime for future checks
                        buf.set_disk_mtime(mtime);
                        buf.set_disk_len(metadata.len());
                    }
                }
                None
            }
            other => {
                self.dialog_state.dialog = other;
                None
            }
        }
    }
    /// Button handler: External conflict - Save As. Transitions to SaveAs dialog.
    pub fn dialog_external_conflict_save_as(&mut self) -> Option<PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(ConfirmDialog::ExternalConflict { buffer_id, .. }) => {
                if let Some(buf) = self.buffer_by_id(buffer_id) {
                    let input = buf
                        .path
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let cursor = input.chars().count();
                    self.dialog_state.dialog = Some(ConfirmDialog::SaveAs {
                        buffer_id,
                        input,
                        cursor,
                        error: None,
                        after_save: None,
                    });
                } else {
                    self.dialog_state.dialog = Some(ConfirmDialog::ExternalConflict {
                        buffer_id,
                        filename: String::new(),
                        focused_btn: btn::RELOAD,
                    });
                }
                None
            }
            other => {
                self.dialog_state.dialog = other;
                None
            }
        }
    }
}
