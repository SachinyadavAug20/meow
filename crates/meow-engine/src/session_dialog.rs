//! Dialog state machine for unsaved-changes confirmation, Save-As, and external file conflicts.
//! Kept in meow-engine (pure state, no gpui) so the UI layer can render dialogs.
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
