//! Workspace switching logic (recent workspaces, dirty guard), split out of
//! `overlays_recent.rs` to stay under the 300 LOC cap.

use crate::view::EditorView;
use gpui::Context;
use meow_engine::session_dialog::{ConfirmDialog, PendingAction, btn};
use meow_engine::workspace::Workspace;
use std::path::Path;

impl EditorView {
    /// Switch to the selected recent workspace: persist the outgoing session,
    /// replace the workspace root, rebuild the file tree / git state, restore
    /// the target workspace's saved session, record the switch, and notify.
    ///
    /// Checks for unsaved/dirty buffers first and opens
    /// `ConfirmDialog::UnsavedMulti` instead of silently losing edits.
    pub(crate) fn switch_to_recent_workspace(&mut self, path: &Path, cx: &mut Context<Self>) {
        // Dirty guard: refuse to switch if any open buffer has unsaved edits.
        let dirty_buffers: Vec<_> = self
            .session
            .workspace
            .buffers
            .iter()
            .filter(|b| b.dirty)
            .collect();
        if !dirty_buffers.is_empty() {
            let buffers: Vec<(meow_core::BufferId, String, Option<String>)> = dirty_buffers
                .iter()
                .map(|b| {
                    (
                        b.id,
                        b.title().to_string(),
                        b.path.as_ref().and_then(|p| {
                            p.file_name()
                                .and_then(|n| n.to_str())
                                .map(|s| s.to_string())
                        }),
                    )
                })
                .collect();
            self.session.dialog_state.dialog = Some(ConfirmDialog::UnsavedMulti {
                buffers,
                pending: PendingAction::SwitchWorkspace {
                    root: path.to_path_buf(),
                },
                focused_btn: btn::DONT_SAVE,
            });
            self.focus_stack.push(crate::focus_stack::UiLayer::Dialog(
                crate::focus_stack::DialogKind::UnsavedChanges,
            ));
            cx.notify();
            return;
        }

        // Persist the outgoing workspace's session first.
        self.persist_workspace_session();
        let root = path.to_path_buf();

        // Rebuild the workspace from scratch for the new root.
        let mut ws = Workspace::new();
        ws.root_dir = Some(root.clone());
        ws.build_file_tree();
        ws.home_screen = true;

        // Clear stale buffers / git state / scroll from the old workspace.
        self.session.workspace = ws;
        self.git_status = meow_engine::git_status::GitStatus::default();
        self.session.workspace.buffer_scroll.clear();
        self.git_blame_info = None;
        self.git_hunk_popover_open = false;
        self.git_hunk_lines.clear();

        // Restore the target workspace's saved session (tabs, cursor, scroll).
        self.restore_workspace_session_if_empty(cx);

        // Record this workspace as most recent.
        let _ = meow_engine::recent_workspaces::record_recent(&root);

        // Restart the workspace watcher so it tracks the new workspace's
        // filesystem/git changes instead of the old one.
        self.restart_workspace_watcher(&root);

        // Refresh the cached project-rules source so the composer badge
        // reflects the new workspace.
        self.luna_ui.rules_source =
            meow_engine::luna::load_project_rules(&root).map(|r| r.source_rel);

        self.session
            .workspace
            .set_status(format!("Switched workspace to {}", root.display()));

        self.recent_picker.open = false;
        cx.notify();
    }
}
