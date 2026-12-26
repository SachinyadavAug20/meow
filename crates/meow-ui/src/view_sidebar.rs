//! Sidebar / explorer-focus actions, split out of `view_actions.rs` to keep
//! that file well under the 300 LOC cap.

use gpui::Context;
use meow_core::Mode;
use meow_engine::explorer::ExplorerAction;
use meow_engine::explorer::FileExplorer;

use crate::view::EditorView;

impl EditorView {
    /// Toggle the Outline sidebar panel (Alt+O). When opened it replaces the
    /// explorer in the sidebar slot; when closed the sidebar closes.
    pub(crate) fn toggle_outline(&mut self, cx: &mut Context<Self>) {
        let next = !self.session.workspace.outline_open;
        self.session.workspace.outline_open = next;
        self.session.workspace.sidebar_open = next;
        if next {
            self.git_sidebar.open = false;
            self.session.vim.mode = Mode::Normal;
        }
        cx.notify();
    }
}

impl EditorView {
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
                self.git_sidebar.open = false;
                self.session.workspace.outline_open = false;
                self.session.workspace.toggle_sidebar();
                if let Some(root) = self.session.workspace.root_dir.as_deref()
                    && self.session.explorer.is_none()
                {
                    self.session.explorer = Some(FileExplorer::new(root));
                }
                self.session.vim.mode = new_mode;
                self.reveal_active_file_if_explorer();
                if let Some(e) = &self.session.explorer {
                    self.scroll_explorer_to(e.selected, gpui::ScrollStrategy::Center);
                }
            }
            // State 2 — open but focused elsewhere: switch to explorer, reveal.
            (true, false) => {
                self.session.vim.mode = new_mode;
                self.reveal_active_file_if_explorer();
                if let Some(e) = &self.session.explorer {
                    self.scroll_explorer_to(e.selected, gpui::ScrollStrategy::Center);
                }
            }
            // State 3 — open and already focused: close sidebar, back to Normal.
            (true, true) => {
                self.session.workspace.toggle_sidebar();
                self.session.vim.mode = new_mode;
            }
        }
        cx.notify();
    }

    /// Reveal the active buffer's file in the explorer when the sidebar is open
    /// (Neo-tree `follow_current_file` behavior).
    pub(crate) fn reveal_active_file_if_explorer(&mut self) {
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
        if let Some(e) = &self.session.explorer {
            self.scroll_explorer_to(e.selected, gpui::ScrollStrategy::Center);
        }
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
            // Keep the explorer prompt state and vim mode consistent so that
            // Ctrl+W / Ctrl+T route to global chords (e.g. closing a scratch
            // tab) rather than leaking into the prompt buffer.
            self.session.vim.mode = Mode::FileExplorer;
            self.session
                .workspace
                .set_status("New file — Enter to create, Esc to cancel");
            cx.notify();
        }
    }

    /// Collapse every expanded directory in the explorer.
    pub(crate) fn explorer_collapse_all(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.session.explorer {
            e.expanded.clear();
            e.refresh();
            self.session.workspace.set_status("Explorer collapsed");
            cx.notify();
        }
    }

    /// Dismiss any open explorer inline-prompt (new file / rename / delete).
    pub(crate) fn dismiss_explorer_prompt(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.session.explorer {
            e.prompt = None;
            cx.notify();
        }
    }
}
