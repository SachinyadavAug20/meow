//! Dialog state machine for unsaved-changes confirmation, Save-As, and
//! external file-conflict resolution.
//!
//! Kept in `meow-engine` (pure state, no `gpui`) so the UI layer (`meow-ui`)
//! can render the dialogs and drive them via [`EditorSession`] methods.

use crate::session::{EditorSession, SessionOutcome};
use meow_core::BufferId;

/// The action that is pending while a confirmation dialog is open. Once the
/// user picks a button, this action is either executed or discarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingAction {
    /// Close only this buffer tab.
    CloseTab(BufferId),
    /// Close every tab except this one.
    CloseOtherTabs(BufferId),
    /// Quit the application.
    QuitApp,
}

/// One open confirmation dialog. The UI layer renders this and calls the
/// matching [`EditorSession`] dialog methods when the user clicks a button or
/// presses a key.
#[derive(Debug, Clone)]
pub enum ConfirmDialog {
    /// One dirty buffer: "Do you want to save the changes you made to X?"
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
    /// External conflict: buffer is dirty and the file changed on disk.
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
    /// Return the indices of all dirty buffers.
    pub fn dirty_buffer_indices(&self) -> Vec<usize> {
        self.workspace
            .buffers
            .iter()
            .enumerate()
            .filter(|(_, b)| b.dirty)
            .map(|(i, _)| i)
            .collect()
    }

    /// Number of dirty buffers.
    pub fn dirty_count(&self) -> usize {
        self.dirty_buffer_indices().len()
    }

    /// Returns `Some(dialog)` if a confirmation dialog is currently open.
    pub fn dialog(&self) -> Option<&ConfirmDialog> {
        self.dialog_state.dialog.as_ref()
    }

    /// Returns `true` if any dialog is open (the editor should not process
    /// normal editing keys while a dialog is open).
    pub fn is_dialog_open(&self) -> bool {
        self.dialog_state.is_open()
    }

    /// Close a dialog without executing its pending action.
    pub fn dialog_cancel(&mut self) {
        self.dialog_state.dialog = None;
    }

    /// Execute the pending action of the current dialog (Save or Save All
    /// path) after the buffer(s) have been written, then clear the dialog.
    fn finish_pending(&mut self) -> Option<PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(ConfirmDialog::UnsavedSingle { pending, .. })
            | Some(ConfirmDialog::UnsavedMulti { pending, .. }) => Some(pending),
            Some(ConfirmDialog::ExternalConflict { .. })
            | Some(ConfirmDialog::SaveAs { .. }) => None,
            None => None,
        }
    }

    /// Button handler: Save (or Save All). Writes the dirty buffer(s) and,
    /// once written, returns the pending action to execute.
    pub fn dialog_save(&mut self) -> Option<PendingAction> {
        let dialog = self.dialog_state.dialog.take();
        match dialog {
            Some(ConfirmDialog::UnsavedSingle { buffer_id, .. }) => {
                if let Some(buf) = self.workspace.buffers.iter_mut().find(|b| b.id == buffer_id) {
                    Self::write_buffer(buf);
                }
                None
            }
            Some(ConfirmDialog::UnsavedMulti { buffers, .. }) => {
                let ids: Vec<BufferId> = buffers.iter().map(|(id, _, _)| *id).collect();
                for id in ids {
                    if let Some(buf) = self.workspace.buffers.iter_mut().find(|b| b.id == id) {
                        Self::write_buffer(buf);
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

    /// Button handler: Don't Save / Discard All. Discards changes and returns
    /// the pending action to execute.
    pub fn dialog_dont_save(&mut self) -> Option<PendingAction> {
        self.finish_pending()
    }

    /// Execute the action that was pending when a dialog opened, after the user
    /// has chosen Save / Don't Save. Called by the UI layer once the dialog
    /// result is known.
    pub fn execute_pending(&mut self, pending: PendingAction, outcome: &mut SessionOutcome) {
        match pending {
            PendingAction::CloseTab(id) => {
                if let Some(idx) = self
                    .workspace
                    .buffers
                    .iter()
                    .position(|b| b.id == id)
                {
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
        }
    }

    /// Write `buf` to its current path. Returns true on success.
    fn write_buffer(buf: &mut meow_core::Buffer) -> bool {
        if buf.path.is_none() {
            return false;
        }
        match std::fs::write(buf.path.as_ref().unwrap(), buf.rope.to_string()) {
            Ok(()) => {
                buf.dirty = false;
                buf.saved_revision = buf.revision;
                true
            }
            Err(_) => false,
        }
    }
}
