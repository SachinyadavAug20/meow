//! File operation command handlers for `EditorSession`.
//!
//! Extracted from `session_commands.rs` to stay under the 300 LOC cap.

use crate::config::is_meow_config_path;
use crate::session::EditorSession;
use crate::session::SessionOutcome;

impl EditorSession {
    /// Handle `SaveBuffer` — save the active buffer to disk.
    pub(crate) fn apply_save_buffer(&mut self, outcome: &mut SessionOutcome) {
        let root_dir = self.workspace.root_dir.as_deref();
        let path_is_config = self
            .workspace
            .active_buffer()
            .and_then(|b| b.path.as_deref())
            .is_some_and(|p| is_meow_config_path(p, root_dir));
        let buf = match self.workspace.active_buffer_mut() {
            Some(b) => b,
            None => return,
        };
        if let Err(e) = buf.save() {
            self.workspace.set_status(format!("Save failed: {e}"));
        } else {
            self.workspace.set_status("Saved".to_string());
            outcome.saved = true;
            if path_is_config {
                outcome.config_reload = true;
            }
        }
    }

    /// Handle `SaveBufferAs(path)` — save the active buffer to a specific path.
    pub(crate) fn apply_save_buffer_as(
        &mut self,
        path: std::path::PathBuf,
        outcome: &mut SessionOutcome,
    ) {
        let path_is_config = is_meow_config_path(&path, self.workspace.root_dir.as_deref());
        let buf = match self.workspace.active_buffer_mut() {
            Some(b) => b,
            None => return,
        };
        match buf.save_as(path) {
            Ok(()) => {
                self.workspace.set_status("Saved".to_string());
                if path_is_config {
                    outcome.config_reload = true;
                }
            }
            Err(e) => self.workspace.set_status(format!("Save failed: {e}")),
        }
    }
}
