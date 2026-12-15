use crate::view::EditorView;
use gpui::Context;
use meow_core::Mode;
use meow_engine::config::resolve_keymaps;

use meow_engine::explorer::{ExplorerAction, FileExplorer};
use meow_engine::grep::LiveGrep;
use std::path::PathBuf;
impl EditorView {
    /// Switch to buffer tab at `idx` (0-based, clamped).
    pub(crate) fn switch_buffer(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.session.workspace.buffers.len() {
            self.session.workspace.switch_buffer(idx);
            self.reveal_active_file_if_explorer();
            cx.notify();
        }
    }

    /// Close the active buffer tab, respecting the dirty-buffer guard.
    pub(crate) fn close_buffer(&mut self, cx: &mut Context<Self>) {
        let len = self.session.workspace.buffers.len();
        if len == 0 {
            return;
        }
        // Check dirty guard.
        if let Some(buf) = self.session.workspace.active_buffer()
            && buf.dirty
        {
            self.session
                .workspace
                .set_status("No write since last change (use :q! to override)");
            return;
        }
        self.session.workspace.close_active_buffer();
        cx.notify();
    }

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
        cx.notify();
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
        cx.notify();
    }

    /// Create a new scratch buffer and enter Insert mode.
    pub(crate) fn new_scratch(&mut self, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.session
            .workspace
            .buffers
            .push(meow_core::Buffer::empty());
        self.session.workspace.active_buffer = self.session.workspace.buffers.len() - 1;
        self.session.vim.mode = Mode::Insert;
        cx.notify();
    }

    /// Open the fuzzy file picker.
    pub(crate) fn open_file_picker(&mut self, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.session.vim.mode = Mode::FilePicker;
        cx.notify();
    }

    /// Open the live grep modal.
    ///
    /// Initializes the grep state and kicks off the filesystem search off the
    /// UI thread so the window never freezes and the overlay never panics on an
    /// empty query or zero matches.
    pub(crate) fn open_live_grep(&mut self, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.session.vim.mode = meow_core::Mode::LiveGrep;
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

    /// Toggle the explorer sidebar.
    ///
    /// Intuitive 3-state behavior:
    ///  1. Sidebar closed (`!sidebar_open`): open it, initialize `FileExplorer`
    ///     if needed, set `Mode::FileExplorer`, and reveal the active file.
    ///  2. Sidebar open but user is in a file or on the Home Screen
    ///     (`sidebar_open && vim.mode != Mode::FileExplorer`): keep the sidebar
    ///     open, switch focus to `Mode::FileExplorer`, and reveal the active
    ///     file.
    ///  3. Sidebar open and already focused
    ///     (`sidebar_open && vim.mode == Mode::FileExplorer`): close the sidebar
    ///     and return to `Mode::Normal`.
    pub(crate) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        let sidebar_open = self.session.workspace.sidebar_open;
        let already_focused = self.session.vim.mode == Mode::FileExplorer;

        let (_new_open, new_mode) = Self::sidebar_transition(sidebar_open, self.session.vim.mode);

        match (sidebar_open, already_focused) {
            // State 1 — closed: open, init explorer, focus it, reveal active file.
            (false, _) => {
                self.session.workspace.toggle_sidebar();
                if let Some(root) = self.session.workspace.root_dir.as_deref()
                    && self.session.explorer.is_none()
                {
                    self.session.explorer = Some(FileExplorer::new(root));
                }
                self.session.vim.mode = new_mode;
                self.reveal_active_file_if_explorer();
            }
            // State 2 — open but focused elsewhere: switch to explorer, reveal.
            (true, false) => {
                self.session.vim.mode = new_mode;
                self.reveal_active_file_if_explorer();
            }
            // State 3 — open and already focused: close sidebar, back to Normal.
            (true, true) => {
                self.session.workspace.toggle_sidebar();
                self.session.vim.mode = new_mode;
            }
        }
        cx.notify();
    }

    /// Pure 3-state sidebar transition. Returns `(new_sidebar_open, new_mode)`.
    ///
    ///  - Closed → open + FileExplorer
    ///  - Open + not focused → stay open + FileExplorer
    ///  - Open + focused → closed + Normal
    fn sidebar_transition(sidebar_open: bool, vim_mode: Mode) -> (bool, Mode) {
        let already_focused = vim_mode == Mode::FileExplorer;
        match (sidebar_open, already_focused) {
            (false, _) => (true, Mode::FileExplorer),
            (true, false) => (true, Mode::FileExplorer),
            (true, true) => (false, Mode::Normal),
        }
    }

    /// Reveal the active buffer's file in the explorer when the sidebar is open
    /// (Neo-tree `follow_current_file` behavior).
    fn reveal_active_file_if_explorer(&mut self) {
        if !self.session.workspace.sidebar_open {
            return;
        }
        let Some(explorer) = &mut self.session.explorer else {
            return;
        };
        let Some(buf) = self.session.workspace.active_buffer() else {
            return;
        };
        let Some(path) = buf.path.as_deref() else {
            return;
        };
        explorer.reveal_path(path);
    }

    /// Select explorer item `idx` (clamped).
    pub(crate) fn explorer_select(&mut self, idx: usize, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.session.explorer {
            e.selected = idx.min(e.items.len().saturating_sub(1));
            cx.notify();
        }
    }

    /// Toggle the selected explorer directory.
    pub(crate) fn explorer_toggle_dir(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.session.explorer {
            e.toggle_dir();
            cx.notify();
        }
    }

    /// Begin the inline "New file" prompt on the explorer.
    pub(crate) fn explorer_new_file(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.session.explorer {
            e.start_prompt(ExplorerAction::Create);
            cx.notify();
        }
    }

    /// Collapse every expanded directory in the explorer.
    pub(crate) fn explorer_collapse_all(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.session.explorer {
            e.expanded.clear();
            e.refresh();
            cx.notify();
        }
    }

    /// Load custom keymaps from `.meow/keymaps.toml` files.
    pub(crate) fn load_keymaps(&mut self, cx: &mut Context<Self>) {
        let root = self.session.workspace.root_dir.clone().unwrap_or_default();
        let keymap_config = resolve_keymaps(&root);
        self.custom_keymaps = keymap_config.keymaps;
        cx.notify();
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
