use crate::view::EditorView;
use gpui::Context;
use meow_core::Mode;
use std::path::PathBuf;

impl EditorView {
    /// Switch to buffer tab at `idx` (0-based, clamped).
    pub(crate) fn switch_buffer(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.session.workspace.buffers.len() {
            self.session.workspace.switch_buffer(idx);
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
        cx.notify();
    }

    /// Open `path` and place the cursor at `(line, col)`.
    pub(crate) fn open_file_at(
        &mut self,
        path: PathBuf,
        line: usize,
        col: usize,
        cx: &mut Context<Self>,
    ) {
        let _idx = self.session.workspace.open_file_replacing_scratch(&path);
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(meow_core::Position { line, col });
        }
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
    pub(crate) fn open_live_grep(&mut self, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.session.vim.mode = meow_core::Mode::LiveGrep;
        cx.notify();
    }

    /// Toggle the explorer sidebar.
    pub(crate) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        // Keep the Home Screen visible when toggling from the Home Screen;
        // the main panel shows the home screen whenever active_buffer() is None.
        self.session.workspace.toggle_sidebar();
        cx.notify();
    }

    /// Select explorer item `idx` (clamped).
    pub(crate) fn explorer_select(&mut self, idx: usize) {
        if let Some(e) = &mut self.session.explorer {
            e.selected = idx.min(e.items.len().saturating_sub(1));
        }
    }

    /// Toggle the selected explorer directory.
    pub(crate) fn explorer_toggle_dir(&mut self) {
        if let Some(e) = &mut self.session.explorer {
            e.toggle_dir();
        }
    }
}
