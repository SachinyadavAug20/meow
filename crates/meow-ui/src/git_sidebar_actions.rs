//! "Draft with Luna" action for the Source Control sidebar.
//!
//! Fetches `git diff --cached` (truncated to 6_000 bytes), opens the Luna
//! dock in DirectChat mode, sets the composer input, and sends the message.

use crate::luna::composer_input::send_luna_message;
use crate::view::EditorView;
use gpui::Context;

impl EditorView {
    /// Draft a Conventional Commit message from the staged diff using Luna.
    ///
    /// Fetches `git diff --cached` (truncated to 6_000 bytes), opens the Luna
    /// dock in DirectChat mode, sets the composer input, and sends the
    /// message.
    pub(crate) fn draft_commit_with_luna(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        let diff = match meow_engine::git_panel::git_staged_diff_truncated(&root, 6_000) {
            Ok(d) => d,
            Err(e) => {
                self.git_sidebar.error = Some(format!("diff failed: {e}"));
                cx.notify();
                return;
            }
        };
        if diff.trim().is_empty() {
            self.git_sidebar.error = Some("No staged changes to draft a commit from".to_string());
            cx.notify();
            return;
        }

        self.git_sidebar.error = None;
        self.luna_ui.chat_input = format!(
            "Write a concise Conventional Commit message (subject <= 72 chars) for this staged diff:\n\n{diff}"
        );
        self.luna.luna_mode = meow_engine::luna::LunaMode::DirectChat;
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = crate::luna::dock_tabs::LunaTab::Chat;
        self.focus_luna_pane();
        send_luna_message(self, cx);
    }
}
