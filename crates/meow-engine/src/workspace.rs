pub use crate::file_entry::FileEntry;
use crate::workspace_index::WorkspaceIndex;
use crate::workspace_scroll::BufferScrollState;
use meow_core::{Buffer, BufferId, Position};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
pub struct Workspace {
    /// Git working-tree root of the opened workspace, if any.
    pub root_dir: Option<PathBuf>,
    pub buffers: Vec<Buffer>,
    pub active_buffer: usize,
    pub file_tree: Vec<FileEntry>,
    pub sidebar_open: bool,
    pub outline_open: bool,
    /// Whether the search panel is currently open.
    pub search_panel_open: bool,
    pub show_relative_numbers: bool,
    pub scroll_top: usize,
    pub scroll_left: usize,
    /// Soft line wrapping (`:set wrap` / `:set nowrap`). Default `true`.
    pub wrap: bool,
    pub minimap: bool,
    /// Inline Git Blame annotation at end of cursor line. Default `false`.
    pub git_blame_inline: bool,
    /// Line bookmarks, keyed by (path, line).
    /// Case-insensitive search (`:set ic` / `:set noic`).
    /// Highlight search matches (`:set hls` / `:set nohls`).
    /// Incremental search (`:set is` / `:set nois`).
    /// Show absolute line numbers (`:set nu` / `:set nonu`).
    pub number: bool,
    /// Case-insensitive search (`:set ic` / `:set noic`).
    pub ignorecase: bool,
    /// Highlight search matches (`:set hls` / `:set nohls`).
    pub hlsearch: bool,
    /// Incremental search (`:set is` / `:set nois`).
    pub incsearch: bool,
    /// Minimum scroll margin (`:set so=N`).
    pub scrolloff: usize,
    /// Viewport top line, synced bidirectionally with EditorView.
    pub viewport_top: usize,
    /// Visible row count, updated every frame from viewport height / line_h.
    pub viewport_rows: usize,
    /// Set when ViewportScroll explicitly updates `viewport_top`.
    pub viewport_scroll_dirty: bool,
    pub git_branch: Option<String>,
    pub status_message: Option<String>,
    /// Line bookmarks, keyed by (path, line).
    pub bookmarks: crate::bookmarks::Bookmarks,
    /// Pre-AI workspace checkpoints (bounded ring of the last 10 snapshots).
    pub checkpoint_ring: crate::checkpoint::CheckpointRing,
    /// When true, the Home Screen is shown instead of an editor buffer.
    pub home_screen: bool,
    /// `<Space>` leader pending; next key completes the sequence.
    pub space_leader_pending: bool,
    /// Auto-insert closing brackets/quotes in Insert mode. Default `true`.
    pub autopairs: bool,
    /// Recently closed file tabs (`Ctrl+Shift+T` reopen).
    pub closed_tabs: Vec<(PathBuf, usize, usize)>,
    /// Per-buffer scroll/viewport state, keyed by `BufferId` (tab-close blank-canvas fix).
    pub buffer_scroll: HashMap<BufferId, BufferScrollState>,
    pub highlighter: crate::syntax::Highlighter,
    /// Background file index for the fuzzy finder and live grep. Populated on a
    /// background thread once the workspace root is known; empty until ready.
    pub index: WorkspaceIndex,
}
impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}

impl Workspace {
    pub fn new() -> Self {
        Self {
            root_dir: None,
            buffers: Vec::new(),
            active_buffer: 0,
            file_tree: Vec::new(),
            sidebar_open: false,
            outline_open: false,
            search_panel_open: false,
            show_relative_numbers: true,
            scroll_top: 0,
            scroll_left: 0,
            scrolloff: 5,
            viewport_top: 0,
            viewport_rows: 30,
            viewport_scroll_dirty: false,
            wrap: true,
            minimap: false,
            git_blame_inline: false,
            bookmarks: crate::bookmarks::Bookmarks::default(),
            ignorecase: false,
            hlsearch: true,
            incsearch: true,
            number: true,
            git_branch: None,
            status_message: None,
            checkpoint_ring: crate::checkpoint::CheckpointRing::new(),
            home_screen: false,
            space_leader_pending: false,
            autopairs: true,
            closed_tabs: Vec::new(),
            buffer_scroll: HashMap::new(),
            highlighter: crate::syntax::Highlighter::new(),
            index: WorkspaceIndex::new(),
        }
    }
    pub fn active_buffer_id(&self) -> Option<BufferId> {
        self.buffers.get(self.active_buffer).map(|b| b.id)
    }
    pub fn active_buffer_mut(&mut self) -> Option<&mut Buffer> {
        self.buffers.get_mut(self.active_buffer)
    }
    pub fn active_buffer(&self) -> Option<&Buffer> {
        self.buffers.get(self.active_buffer)
    }
    /// Open a file in a new buffer tab (or switch to it if already open).
    pub fn open_file(&mut self, path: &Path) {
        // Check if already open
        if let Some(idx) = self
            .buffers
            .iter()
            .position(|b| b.path.as_deref() == Some(path))
        {
            self.active_buffer = idx;
            return;
        }
        match Buffer::from_file(path) {
            Ok(buffer) => {
                self.active_buffer = self.buffers.len();
                self.buffers.push(buffer);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let mut buffer = Buffer::empty();
                buffer.path = Some(path.to_path_buf());
                buffer.language = meow_core::Language::from_path(path);
                self.active_buffer = self.buffers.len();
                self.buffers.push(buffer);
            }
            Err(e) => {
                self.status_message = Some(format!("Failed to open {}: {e}", path.display()));
            }
        }
    }
    /// If the only open buffer is an unmodified empty scratch buffer, replace
    /// it with the given file buffer so `scratch` never pollutes the tab bar.
    /// Returns the index of the new buffer.
    pub fn open_file_replacing_scratch(&mut self, path: &Path) -> usize {
        if let Some(idx) = self
            .buffers
            .iter()
            .position(|b| b.path.as_deref() == Some(path))
        {
            self.active_buffer = idx;
            self.home_screen = false;
            return idx;
        }
        if self.buffers.len() == 1 {
            let b = &self.buffers[0];
            if b.path.is_none() && b.line_count() <= 1 && !b.dirty {
                let mut new_buf = match Buffer::from_file(path) {
                    Ok(buf) => buf,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        let mut empty = Buffer::empty();
                        empty.path = Some(path.to_path_buf());
                        empty.language = meow_core::Language::from_path(path);
                        empty
                    }
                    Err(_) => return self.active_buffer,
                };
                new_buf.dirty = false;
                self.buffers[0] = new_buf;
                self.active_buffer = 0;
                self.home_screen = false;
                // Replaced scratch content: reset scroll to top of the new file.
                self.scroll_top = 0;
                self.scroll_left = 0;
                return 0;
            }
        }
        match Buffer::from_file(path) {
            Ok(buffer) => {
                self.save_active_scroll();
                self.active_buffer = self.buffers.len();
                self.buffers.push(buffer);
                self.home_screen = false;
                self.load_active_scroll();
                self.active_buffer
            }
            Err(_) => self.active_buffer,
        }
    }
    /// Close the current buffer tab.
    pub fn close_active_buffer(&mut self) {
        if self.buffers.is_empty() {
            return;
        }
        // Record the closed tab (path + cursor) before removing, so
        // `Ctrl+Shift+T` can reopen it at its last position.
        let removed = self.buffers.remove(self.active_buffer);
        if let Some(path) = removed.path.clone()
            && !path.as_os_str().is_empty()
        {
            let pos = removed.cursor_position();
            // Deduplicate and keep the stack bounded to 16 entries.
            self.closed_tabs.retain(|(p, _, _)| p != &path);
            if self.closed_tabs.len() >= 16 {
                self.closed_tabs.remove(0);
            }
            self.closed_tabs.push((path, pos.line, pos.col));
        }
        if self.buffers.is_empty() {
            // No buffers left: push a fresh scratch and show the Home Screen.
            self.buffers.push(Buffer::empty());
            self.active_buffer = 0;
            self.home_screen = true;
            self.status_message = None;
            self.scroll_top = 0;
            self.scroll_left = 0;
            self.buffer_scroll.clear();
            return;
        }
        if self.active_buffer >= self.buffers.len() {
            self.active_buffer = self.buffers.len() - 1;
        }
        self.load_active_scroll();
    }
    pub fn next_buffer(&mut self) {
        if self.buffers.is_empty() {
            return;
        }
        self.home_screen = false;
        self.active_buffer = (self.active_buffer + 1) % self.buffers.len();
    }
    pub fn prev_buffer(&mut self) {
        if self.buffers.is_empty() {
            return;
        }
        self.home_screen = false;
        self.active_buffer = self.active_buffer.saturating_sub(1);
        if self.active_buffer >= self.buffers.len() {
            self.active_buffer = 0;
        }
    }
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_open = !self.sidebar_open;
    }
    pub fn set_ignorecase(&mut self, enabled: bool) {
        self.ignorecase = enabled;
    }
    pub fn set_autopairs(&mut self, enabled: bool) {
        self.autopairs = enabled;
    }
    pub fn set_hlsearch(&mut self, enabled: bool) {
        self.hlsearch = enabled;
    }
    pub fn set_incsearch(&mut self, enabled: bool) {
        self.incsearch = enabled;
    }
    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some(msg.into());
    }
    /// Clamp the active buffer's cursor to normal-mode column bounds (`col <= line_len - 1`), called when leaving Insert/Replace mode.
    pub fn clamp_cursor_to_normal(&mut self) {
        if let Some(buf) = self.active_buffer_mut() {
            let pos = buf.cursor_position();
            let line_len = buf.line_len(pos.line).unwrap_or(0);
            let new_col = pos.col.saturating_sub(1).min(line_len.saturating_sub(1));
            buf.set_cursor_position(Position {
                line: pos.line,
                col: new_col,
            });
        }
    }
    /// Clamp `buf`'s cursor to a real character (`col < line_len`) when the
    /// line is non-empty. Used for Normal-mode cursor placement.
    pub(crate) fn clamp_normal_cursor(buf: &mut Buffer) {
        let pos = buf.cursor_position();
        let line_len = buf.line_len(pos.line).unwrap_or(0);
        if line_len > 0 && pos.col >= line_len {
            buf.set_cursor_position(Position {
                line: pos.line,
                col: line_len.saturating_sub(1),
            });
        }
    }
}
