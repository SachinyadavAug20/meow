//! External file-change detection for the active buffer.
//!
//! Called on tab switch and window focus regain (no background polling thread).
//! Kept separate from `session_dialog.rs` to stay under the 300 LOC cap.

use crate::session::EditorSession;
use crate::session_dialog::btn;

impl EditorSession {
    /// Check the active buffer against the file on disk.
    ///
    /// - Disk deleted → mark buffer dirty, show status notice.
    /// - Disk modified + buffer clean → auto-reload from disk, show status.
    /// - Disk modified + buffer dirty → open `ExternalConflict` dialog.
    ///
    /// Returns `true` if the UI should redraw (dialog opened or status set).
    pub fn check_active_buffer_external_changes(&mut self) -> bool {
        // Never overwrite an already-open dialog (UnsavedSingle, UnsavedMulti,
        // SaveAs, ExternalConflict) when the window regains focus on
        // Wayland/Hyprland. The dialog takes precedence over disk-change checks.
        if self.dialog_state.dialog.is_some() {
            return false;
        }
        let Some(buf) = self.workspace.active_buffer() else {
            return false;
        };
        let Some(path) = buf.path.clone() else {
            return false;
        };
        if !buf.disk_changed() {
            return false;
        }
        let Ok(metadata) = std::fs::metadata(&path) else {
            // File deleted on disk.
            if let Some(cur) = self.workspace.active_buffer_mut() {
                cur.dirty = true;
            }
            self.workspace
                .set_status(format!("{} was deleted on disk", path.display()));
            return true;
        };
        let new_mtime = metadata.modified().ok();
        let new_len = metadata.len();
        if !buf.dirty {
            // Clean buffer: auto-reload from disk.
            match meow_core::Buffer::from_file(&path) {
                Ok(new_buf) => {
                    if let Some(cur) = self.workspace.active_buffer_mut() {
                        *cur = new_buf;
                        cur.set_disk_mtime(new_mtime.unwrap_or(std::time::SystemTime::now()));
                        cur.set_disk_len(new_len);
                    }
                    self.workspace.set_status(format!(
                        "Reloaded {} from disk",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ));
                }
                Err(e) => self.workspace.set_status(format!(
                    "Failed to reload {} from disk: {e}",
                    path.display()
                )),
            }
        } else {
            // Dirty buffer: open conflict dialog.
            let id = buf.id;
            let filename = buf.title().to_string();
            self.dialog_state.dialog =
                Some(crate::session_dialog::ConfirmDialog::ExternalConflict {
                    buffer_id: id,
                    filename,
                    focused_btn: btn::RELOAD,
                });
        }
        true
    }
}
