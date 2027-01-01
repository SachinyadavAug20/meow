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
                        // Reloading clean content from disk clears the dirty
                        // state so the tab stops showing the amber dirty dot.
                        cur.dirty = false;
                        cur.saved_revision = cur.revision;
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

    /// Check every open buffer for external file changes, without overwriting
    /// unsaved work.
    ///
    /// - Clean buffer + file modified → auto-reload from disk, clamp cursor &
    ///   scroll to the new bounds, clear any prior conflict.
    /// - Dirty buffer + file modified → set `disk_conflict = true` so the UI
    ///   can show a conflict banner (never overwrite user edits).
    /// - File deleted → mark the buffer dirty and surface a status notice.
    ///
    /// Returns the number of buffers that changed on disk.
    pub fn check_all_buffers_external_changes(&mut self) -> usize {
        let mut changed = 0;
        let buffer_ids: Vec<meow_core::BufferId> =
            self.workspace.buffers.iter().map(|b| b.id).collect();
        for id in buffer_ids {
            let Some(path) = self
                .workspace
                .buffers
                .iter()
                .find(|b| b.id == id)
                .and_then(|b| b.path.clone())
            else {
                continue;
            };
            let is_dirty = self
                .workspace
                .buffers
                .iter()
                .find(|b| b.id == id)
                .map(|b| b.dirty)
                .unwrap_or(false);
            let disk_changed = self
                .workspace
                .buffers
                .iter()
                .find(|b| b.id == id)
                .map(|b| b.disk_changed())
                .unwrap_or(false);
            if !disk_changed {
                continue;
            }
            let Ok(metadata) = std::fs::metadata(&path) else {
                // Deleted on disk.
                if let Some(buf) = self.workspace.buffers.iter_mut().find(|b| b.id == id) {
                    buf.dirty = true;
                    buf.disk_conflict = false;
                    changed += 1;
                }
                self.workspace.set_status(format!(
                    "{} was deleted on disk",
                    path.file_name().unwrap_or_default().to_string_lossy()
                ));
                continue;
            };
            let new_mtime = metadata.modified().ok();
            let new_len = metadata.len();
            if is_dirty {
                // Never overwrite unsaved edits — flag the conflict instead.
                if let Some(buf) = self.workspace.buffers.iter_mut().find(|b| b.id == id) {
                    buf.disk_conflict = true;
                    buf.set_disk_mtime(new_mtime.unwrap_or(std::time::SystemTime::now()));
                    buf.set_disk_len(new_len);
                }
                changed += 1;
            } else {
                // Clean buffer: auto-reload from disk.
                match meow_core::Buffer::from_file(&path) {
                    Ok(new_buf) => {
                        if let Some(cur) = self.workspace.buffers.iter_mut().find(|b| b.id == id) {
                            *cur = new_buf;
                            cur.dirty = false;
                            cur.disk_conflict = false;
                            cur.saved_revision = cur.revision;
                            cur.set_disk_mtime(new_mtime.unwrap_or(std::time::SystemTime::now()));
                            cur.set_disk_len(new_len);
                            // Clamp cursor and scroll to the new buffer bounds.
                            cur.cursor = cur.clamp_pos(cur.cursor, true);
                            self.workspace.clamp_scroll_for_active_buffer();
                        }
                    }
                    Err(e) => {
                        self.workspace.set_status(format!(
                            "Failed to reload {} from disk: {e}",
                            path.display()
                        ));
                    }
                }
                changed += 1;
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::Workspace;

    #[test]
    fn clean_reload_clears_dirty_dot() {
        // A clean buffer backed by a real file. Modify the file on disk, then
        // run the external-change check: it should auto-reload and clear dirty.
        let f1 = std::env::temp_dir().join(format!("meow_reload_dirty_{}", std::process::id()));
        std::fs::write(&f1, "original").unwrap();

        let mut ws = Workspace::new();
        let buf = meow_core::Buffer::from_file(&f1).unwrap();
        assert!(!buf.dirty);
        ws.buffers.push(buf);
        let mut session = EditorSession::new(ws);

        // Modify the file on disk (simulating an external change).
        std::fs::write(&f1, "modified on disk").unwrap();

        let result = session.check_active_buffer_external_changes();
        assert!(result, "should process external changes");

        // The buffer should have been reloaded from disk and no longer be dirty.
        let cur = session.workspace.active_buffer().unwrap();
        assert!(!cur.dirty, "reloaded buffer should not be dirty");
        assert_eq!(cur.saved_revision, cur.revision);

        let _ = std::fs::remove_file(&f1);
    }
}
