use crate::view::EditorView;
use gpui::{Context, ScrollHandle, ScrollStrategy};
use meow_core::Mode;
use meow_engine::config::resolve_keymaps;

use meow_engine::grep::LiveGrep;
use std::path::PathBuf;
impl EditorView {
    /// Open `path` in a new buffer tab (smart scratch replacement).
    pub(crate) fn open_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let _idx = self.session.workspace.open_file_replacing_scratch(&path);
        // Record in session state (MRU).
        self.state_store.record_file_open(&path);
        // Reset vertical scroll so the newly opened file starts at line 1;
        // the ShapedLineCache is invalidated automatically on the next render
        // because `sync` keys on `buffer_id`.
        self.session.workspace.scroll_top = 0;
        // Always land in Normal mode focused on the editor after opening a file.
        self.session.vim.mode = Mode::Normal;
        self.reveal_active_file_if_explorer();
        if let Some(e) = &self.session.explorer {
            self.scroll_explorer_to(e.selected, ScrollStrategy::Center);
        }
        self.sync_preview_state(cx);
        self.lsp_open_active_document();
        // Reset the preview scroll so each newly opened preview starts at top.
        self.preview_scroll_handle = ScrollHandle::new();
        cx.notify();
        self.persist_workspace_session();
    }

    /// Open `path` and place the cursor at `(line, col)`.
    ///
    /// Also leaves the Home Screen, enters Normal mode, syncs the scroll to the
    /// target line, and reveals the file in the explorer — so clicking a grep
    /// match jumps straight to the exact line and closes the modal.
    pub(crate) fn open_file_at(
        &mut self,
        path: PathBuf,
        line: usize,
        col: usize,
        cx: &mut Context<Self>,
    ) {
        let _idx = self.session.workspace.open_file_replacing_scratch(&path);
        // Record in session state (MRU).
        self.state_store.record_file_open(&path);
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(meow_core::Position { line, col });
        }
        self.session.workspace.home_screen = false;
        self.session.vim.mode = Mode::Normal;
        self.sync_scroll(line);
        self.reveal_active_file_if_explorer();
        if let Some(e) = &self.session.explorer {
            self.scroll_explorer_to(e.selected, ScrollStrategy::Center);
        }
        self.sync_preview_state(cx);
        self.lsp_open_active_document();
        // Reset the preview scroll so each newly opened preview starts at top.
        self.preview_scroll_handle = ScrollHandle::new();
        cx.notify();
    }

    /// Create a new scratch buffer and enter Insert mode.
    pub(crate) fn new_scratch(&mut self, cx: &mut Context<Self>) {
        // Clear any stale status message when creating a scratch buffer.
        self.session.workspace.status_message = None;
        self.session.workspace.home_screen = false;
        self.session
            .workspace
            .buffers
            .push(meow_core::Buffer::empty());
        self.session.workspace.active_buffer = self.session.workspace.buffers.len() - 1;
        self.session.vim.mode = Mode::Insert;
        // Dismiss any open explorer prompt so Ctrl+W closes the scratch tab,
        // not the prompt.
        self.dismiss_explorer_prompt(cx);
        self.sync_preview_state(cx);
        cx.notify();
    }

    /// Close the buffer tab at `idx` (any tab, not just the active one),
    /// respecting the dirty-buffer guard. Used by the tab bar's ✕ button and
    /// middle-click. Re-syncs the preview state so a closed image/markdown
    /// tab never leaves a stale preview behind.
    pub(crate) fn close_buffer_at(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx >= self.session.workspace.buffers.len() {
            return;
        }
        // Check dirty guard on the targeted buffer → open ConfirmDialog.
        // Scratch buffers (`is_scratch`) never trigger the "Save changes?"
        // close/exit nag unless the user explicitly saves.
        let buf = &self.session.workspace.buffers[idx];
        if buf.dirty && !buf.is_scratch {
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
        if self.session.workspace.close_buffer_at(idx) {
            self.split.clamp_index(self.session.workspace.buffers.len());
            // Dismiss any completion popup that belonged to the closing buffer.
            self.session.completion_state.completion.dismiss();
            // Clear stale status message when switching to a surviving buffer.
            self.session.workspace.status_message = None;
            self.reveal_active_file_if_explorer();
            self.sync_preview_state(cx);
            cx.notify();
            self.persist_workspace_session();
        }
    }

    /// Open the live grep modal.
    ///
    /// Initializes the grep state and kicks off the filesystem search off the
    /// UI thread so the window never freezes and the overlay never panics on an
    /// empty query or zero matches.
    pub(crate) fn open_live_grep(&mut self, cx: &mut Context<Self>) {
        self.close_all_modals();
        self.session.workspace.home_screen = false;
        self.session.vim.mode = meow_core::Mode::LiveGrep;
        self.focus_stack.push(crate::focus_stack::UiLayer::Modal(
            crate::focus_stack::ModalKind::LiveGrep,
        ));
        self.start_live_grep(cx, "".to_string());
        cx.notify();
    }

    /// Start (or restart) a live-grep search for `query` off the UI thread.
    ///
    /// The blocking filesystem walk + scan runs on GPUI's background executor;
    /// when it completes the result is applied to `self.session.grep` through
    /// a `WeakEntity`-guarded update so it can never panic if the user closes
    /// the modal or switches views in the meantime.
    fn start_live_grep(&mut self, cx: &mut Context<Self>, query: String) {
        let root_dir = self.session.workspace.root_dir.clone().unwrap_or_default();
        if self.session.grep.is_none() {
            self.session.grep = Some(LiveGrep::new(&root_dir));
        }
        if let Some(g) = self.session.grep.as_mut() {
            g.set_query(query);
        }
        // Reset the debounce generation so any in-flight async task from a
        // previous search is stale and will abort.
        self.grep_generation = 0;
        self.is_grep_searching = false;
        let q = self
            .session
            .grep
            .as_ref()
            .map(|g| g.query.clone())
            .unwrap_or_default();
        let root = self.session.workspace.root_dir.clone().unwrap_or_default();
        // Use the workspace index's cached file list when ready so grep skips
        // the redundant fs::read_dir directory walk and runs pure
        // rayon::par_iter over indexed files.
        let indexed_files = if self.session.workspace.index.is_ready() {
            self.session.workspace.index.files()
        } else {
            Vec::new()
        };
        cx.spawn(async move |this, cx| {
            let grep = cx
                .background_executor()
                .spawn(async move {
                    let mut grep = LiveGrep::new(&root);
                    grep.set_query(q);
                    if indexed_files.is_empty() {
                        grep.search(); // blocking FS + CPU, off the UI thread
                    } else {
                        grep.search_files(indexed_files);
                    }
                    grep
                })
                .await;
            if let Some(view) = this.upgrade() {
                view.update(cx, |view, cx| {
                    view.session.grep = Some(grep);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Load custom keymaps from `.meow/keymaps.toml` files.
    pub(crate) fn load_keymaps(&mut self, cx: &mut Context<Self>) {
        let root = self.session.workspace.root_dir.clone().unwrap_or_default();
        let keymap_config = resolve_keymaps(&root);
        self.custom_keymaps = keymap_config.keymaps;
        cx.notify();
    }

    /// Close every overlay/picker modal cleanly: palette, theme picker,
    /// symbol pickers, recent picker, branch picker, snippet picker,
    /// find/replace, keybindings, goto line, inline edit, file picker,
    /// live grep, command/search modes. Called at the top of every open_*
    /// method and Activity Rail click handler to enforce modal mutual
    /// exclusion.
    #[allow(dead_code)]
    pub(crate) fn close_all_modals(&mut self) {
        self.palette_open = false;
        self.theme_picker_open = false;
        self.settings_open = false;
        self.settings_theme_preview.clear();
        self.keybindings_open = false;
        self.find_replace_open = false;
        self.luna_ui.inline_edit_open = false;
        self.goto_line_input = None;
        self.session.vim.mode = meow_core::Mode::Normal;
        if let Some(e) = self.session.explorer.as_mut() {
            e.prompt = None;
        }
        self.symbol_picker.open = false;
        self.ws_symbol_picker.open = false;
        self.branch_picker.open = false;
        self.snippet_picker.open = false;
        self.recent_picker.open = false;
        self.session.grep = None;
        self.focus_stack.clear_modals();
        self.focus_stack
            .remove(crate::focus_stack::UiLayer::InlineEdit);
        self.focus_stack
            .remove(crate::focus_stack::UiLayer::FindReplace);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use meow_core::Mode;

    #[test]
    fn sidebar_transition_closed_opens_and_focuses_explorer() {
        let (open, mode) = EditorView::sidebar_transition(false, Mode::Normal);
        assert!(open, "sidebar should open when closed");
        assert_eq!(
            mode,
            Mode::FileExplorer,
            "mode should switch to FileExplorer"
        );
    }
}
