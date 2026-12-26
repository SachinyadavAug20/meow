//! Buffer lifecycle actions (switch, close, open file), split out of
//! `view_actions.rs` to stay under the 300 LOC cap.

use crate::view::EditorView;
use gpui::Context;
use meow_core::Mode;

impl EditorView {
    /// Switch to buffer tab at `idx` (0-based, clamped).
    pub(crate) fn switch_buffer(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.session.workspace.buffers.len() {
            // Clear any stale status message (e.g. "Reloaded X from disk")
            // before switching so it doesn't carry over to the new tab.
            self.session.workspace.status_message = None;
            self.session.workspace.switch_buffer(idx);
            self.reveal_active_file_if_explorer();
            self.sync_preview_state(cx);
            self.lsp_open_active_document();
            // External disk-change detection on tab switch.
            if self.session.check_active_buffer_external_changes() {
                cx.notify();
            }
        }
        // Dismiss any open explorer prompt so Ctrl+W / Ctrl+T can't leak
        // into it after switching tabs.
        self.dismiss_explorer_prompt(cx);
        self.persist_workspace_session();
    }

    /// Close the active buffer tab, respecting the dirty-buffer guard.
    pub(crate) fn close_buffer(&mut self, cx: &mut Context<Self>) {
        let len = self.session.workspace.buffers.len();
        if len == 0 {
            return;
        }
        // Check dirty guard → open ConfirmDialog instead of just refusing.
        if let Some(buf) = self.session.workspace.active_buffer()
            && buf.dirty
        {
            let id = buf.id;
            let filename = buf.title().to_string();
            let rel_path = buf.path.as_ref().and_then(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string())
            });
            self.session.dialog_state.dialog =
                Some(meow_engine::session_dialog::ConfirmDialog::UnsavedSingle {
                    buffer_id: id,
                    filename,
                    rel_path,
                    pending: meow_engine::session_dialog::PendingAction::CloseTab(id),
                    focused_btn: meow_engine::session_dialog::btn::SAVE,
                });
            cx.notify();
            return;
        }
        // Capture the closing buffer's identity before it is removed.
        let closing = self
            .session
            .workspace
            .active_buffer()
            .map(|b| (b.path.clone(), b.language))
            .unwrap_or((None, meow_core::Language::PlainText));
        let idx = self.session.workspace.active_buffer;
        let removed = self.session.workspace.buffers.remove(idx);
        if let Some(path) = removed.path.as_deref()
            && !path.as_os_str().is_empty()
        {
            let pos = removed.cursor_position();
            // Deduplicate and keep the stack bounded to 16 entries.
            let path_owned = path.to_path_buf();
            self.session
                .workspace
                .closed_tabs
                .retain(|(p, _, _)| p != &path_owned);
            if self.session.workspace.closed_tabs.len() >= 16 {
                self.session.workspace.closed_tabs.remove(0);
            }
            self.session
                .workspace
                .closed_tabs
                .push((path_owned, pos.line, pos.col));
        }
        // Close the LSP document for the closed buffer's path.
        if let (Some(path), language) = closing {
            self.lsp_close_document_for_path(&path, language);
        }
        if self.session.workspace.buffers.is_empty() {
            // No buffers left: push a fresh scratch and show the Home Screen.
            self.session
                .workspace
                .buffers
                .push(meow_core::Buffer::empty());
            self.session.workspace.active_buffer = 0;
            self.session.workspace.home_screen = true;
            self.session.workspace.status_message = None;
            self.session.workspace.scroll_top = 0;
            self.session.workspace.scroll_left = 0;
            self.session.workspace.buffer_scroll.clear();
            return;
        }
        if self.session.workspace.active_buffer >= self.session.workspace.buffers.len() {
            self.session.workspace.active_buffer =
                self.session.workspace.buffers.len().saturating_sub(1);
        }
        self.split.clamp_index(self.session.workspace.buffers.len());
        self.session.workspace.load_active_scroll();
        // Dismiss any open explorer prompt.
        self.dismiss_explorer_prompt(cx);
        self.persist_workspace_session();
        let _ = closing;
    }

    /// Open the fuzzy file picker.
    pub(crate) fn open_file_picker(&mut self, cx: &mut Context<Self>) {
        self.close_all_modals();
        self.session.workspace.home_screen = false;
        self.session.vim.mode = Mode::FilePicker;
        self.focus_stack.push(crate::focus_stack::UiLayer::Modal(
            crate::focus_stack::ModalKind::FuzzyFinder,
        ));
        cx.notify();
    }
}
