//! Workspace-related actions (Open Folder, apply_workspace_root), split out
//! of `view_actions.rs` to stay under the 300 LOC cap.

use crate::view::EditorView;
use gpui::{Context, PathPromptOptions};
use meow_engine::session_dialog::{ConfirmDialog, PendingAction, btn};
use meow_engine::workspace::Workspace;
use std::path::Path;

impl EditorView {
    /// Open the native OS directory picker and, once a folder is chosen, apply
    /// it as the unified workspace root via `apply_workspace_root`.
    ///
    /// Does NOT clear `home_screen` before a folder is chosen — if the user
    /// cancels, the Home Screen stays visible.
    pub(crate) fn open_folder_dialog(&mut self, cx: &mut Context<Self>) {
        let options = PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        };
        let receiver = cx.prompt_for_paths(options);
        let _weak = cx.weak_entity();
        cx.spawn(async move |_this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
                && let Some(view) = _this.upgrade()
            {
                view.update(cx, |view, cx| {
                    view.apply_workspace_root(&path, cx);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        cx.notify();
    }

    /// Unified workspace-root switcher used by "Open Folder", recent-workspace
    /// switching, and any other flow that replaces the workspace root.
    ///
    /// Before replacing the root, checks for unsaved/dirty buffers and opens
    /// `ConfirmDialog::UnsavedMulti` instead of silently losing edits.
    ///
    /// When switching root, consistently updates ALL subsystems:
    /// `workspace.root_dir`, `build_file_tree()`, file index, explorer, git
    /// status, grep, keymaps, split, file watcher, and LSP manager.
    pub(crate) fn apply_workspace_root(&mut self, root: &Path, cx: &mut Context<Self>) {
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
                    root: root.to_path_buf(),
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

        let root = root.to_path_buf();

        // Rebuild the workspace from scratch for the new root.
        let mut ws = Workspace::new();
        ws.root_dir = Some(root.clone());
        ws.build_file_tree();
        ws.home_screen = false;

        // Rebuild the file index for the new root.
        ws.index = meow_engine::workspace_index::WorkspaceIndex::new();

        // Clear stale buffers / git state / scroll from the old workspace.
        self.session.workspace = ws;
        self.git_status = meow_engine::git_status::GitStatus::default();
        self.session.workspace.buffer_scroll.clear();
        self.git_blame_info = None;
        self.git_hunk_popover_open = false;
        self.git_hunk_lines.clear();

        // Rebuild the explorer for the new root.
        self.session.explorer = Some(meow_engine::explorer::FileExplorer::new(&root));

        // Reset grep state for the new root.
        self.session.grep = None;

        // Reload keymaps for the new root (.meow/keymaps.toml).
        self.load_keymaps(cx);

        // Reset the split state for the new workspace.
        self.split = crate::split_state::SplitState::default();

        // Restart the workspace watcher so it tracks the new root.
        self.restart_workspace_watcher(&root);

        // Reset/re-root the LSP manager for the new root.
        self.lsp = meow_lsp::manager::LspManager::new(None);

        self.session
            .workspace
            .set_status(format!("Opened folder {}", root.display()));

        cx.notify();
    }
}
