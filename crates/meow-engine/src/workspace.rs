use crate::ignore::IgnoreFilter;
use crate::workspace_index::WorkspaceIndex;
use meow_core::{Buffer, BufferId, Language, Position};
use std::path::{Path, PathBuf};
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub open: bool,
    pub children: Vec<FileEntry>,
}
impl FileEntry {
    pub fn new(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let is_dir = path.is_dir();
        Self {
            path,
            name,
            is_dir,
            open: false,
            children: Vec::new(),
        }
    }
}
pub struct Workspace {
    pub root_dir: Option<PathBuf>,
    pub buffers: Vec<Buffer>,
    pub active_buffer: usize,
    pub file_tree: Vec<FileEntry>,
    pub sidebar_open: bool,
    pub show_relative_numbers: bool,
    pub scroll_top: usize,
    pub scroll_left: usize,
    /// Soft line wrapping (`:set wrap` / `:set nowrap`). Default `true`.
    pub wrap: bool,
    /// Minimap visibility (`:set minimap` / `:set nominimap`). Default `true`
    /// on wide windows, auto-hidden on narrow splits.
    pub minimap: bool,
    /// Case-insensitive search (`:set ic` / `:set noic`).
    pub ignorecase: bool,
    /// Highlight search matches (`:set hls` / `:set nohls`).
    pub hlsearch: bool,
    /// Incremental search (`:set is` / `:set nois`).
    pub incsearch: bool,
    /// Show absolute line numbers (`:set nu` / `:set nonu`).
    pub number: bool,
    /// Resolved git branch name (read once from `.git/HEAD` on workspace open).
    pub git_branch: Option<String>,
    pub status_message: Option<String>,
    /// When true, the Home Screen is shown instead of an editor buffer.
    pub home_screen: bool,
    /// `<Space>` leader was just pressed; the next key completes the sequence.
    /// Used for `<Space>ff`, `<Space>fg`, `<Space>th`, `<Space>p`, `<Space>e`
    /// from the Home Screen and Normal mode.
    pub space_leader_pending: bool,
    pub highlighter: crate::syntax::Highlighter,
    /// Background file index for the fuzzy finder and live grep. Populated on a
    /// background thread once the workspace root is known; empty until ready.
    pub index: WorkspaceIndex,
}
impl Workspace {
    pub fn new() -> Self {
        Self {
            root_dir: None,
            buffers: Vec::new(),
            active_buffer: 0,
            file_tree: Vec::new(),
            sidebar_open: false,
            show_relative_numbers: true,
            scroll_top: 0,
            scroll_left: 0,
            wrap: true,
            minimap: true,
            ignorecase: false,
            hlsearch: true,
            incsearch: true,
            number: true,
            git_branch: None,
            status_message: None,
            home_screen: false,
            space_leader_pending: false,
            highlighter: crate::syntax::Highlighter::new(),
            index: WorkspaceIndex::new(),
        }
    }
    /// Resolve the canonical workspace root from an optional CLI path.
    ///
    /// - `None` → the current working directory.
    /// - `Some(p)` → `p` made absolute relative to `cwd`, then canonicalized.
    ///   Directories are returned as-is; files (or non-existent paths) fall back
    ///   to their parent directory, or `cwd` when there is no usable parent.
    ///
    /// The result is always absolute and never an empty `OsStr`, so
    /// `fs::read_dir(root)` and `Path::parent()` on CLI filenames like
    /// `Cargo.toml` (whose parent is `""`) never silently fail.
    pub fn resolve_workspace_root(cli_path: Option<&Path>) -> PathBuf {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let Some(cli_path) = cli_path else {
            return cwd;
        };
        let abs = if cli_path.is_absolute() {
            cli_path.to_path_buf()
        } else {
            cwd.join(cli_path)
        };
        let resolved = std::fs::canonicalize(&abs).unwrap_or(abs);
        if resolved.is_dir() {
            return resolved;
        }
        // File or not-yet-existent path: use its parent directory.
        match resolved.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
            _ => cwd,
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
            Err(e) => {
                self.status_message = Some(format!("Failed to open {}: {e}", path.display()));
            }
        }
    }
    /// Close the current buffer tab.
    pub fn close_active_buffer(&mut self) {
        if self.buffers.is_empty() {
            return;
        }
        self.buffers.remove(self.active_buffer);
        if self.buffers.is_empty() {
            // No buffers left: push a fresh scratch and show the Home Screen.
            self.buffers.push(Buffer::empty());
            self.active_buffer = 0;
            self.home_screen = true;
            return;
        }
        if self.active_buffer >= self.buffers.len() {
            self.active_buffer = self.buffers.len() - 1;
        }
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
    pub fn toggle_relative_numbers(&mut self) {
        self.show_relative_numbers = !self.show_relative_numbers;
    }
    pub fn set_relative_numbers(&mut self, enabled: bool) {
        self.show_relative_numbers = enabled;
    }
    pub fn set_ignorecase(&mut self, enabled: bool) {
        self.ignorecase = enabled;
    }
    pub fn set_hlsearch(&mut self, enabled: bool) {
        self.hlsearch = enabled;
    }
    pub fn set_incsearch(&mut self, enabled: bool) {
        self.incsearch = enabled;
    }
    pub fn set_number(&mut self, enabled: bool) {
        self.number = enabled;
    }
    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some(msg.into());
    }
    /// Clamp the active buffer's cursor to normal-mode column bounds
    /// (`col <= line_len - 1`), called when leaving Insert/Replace mode.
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
    /// Build the file tree from the root directory.
    pub fn build_file_tree(&mut self) {
        let root = match &self.root_dir {
            Some(r) => r.clone(),
            None => return,
        };
        let ignore = IgnoreFilter::load(&root.join(crate::config::MEOW_DIR).join("ignore"));
        self.file_tree = Self::scan_dir(&root, &ignore);
        self.index = WorkspaceIndex::build_index(&root);
    }
    fn scan_dir(dir: &Path, ignore: &IgnoreFilter) -> Vec<FileEntry> {
        let mut entries: Vec<FileEntry> = Vec::new();
        let Ok(read_dir) = std::fs::read_dir(dir) else {
            return entries;
        };
        let mut items: Vec<_> = read_dir
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name();
                let name_str = name.to_string_lossy();
                // Skip common ignore patterns
                !matches!(
                    name_str.as_ref(),
                    ".git" | "target" | "node_modules" | ".DS_Store" | "tmp_qa"
                )
                // Skip `.meow/ignore`-listed paths (relative to workspace root).
                && !ignore.is_ignored(&e.path())
            })
            .collect();
        items.sort_by(|a, b| {
            let a_is_dir = a.file_type().is_ok_and(|ft| ft.is_dir());
            let b_is_dir = b.file_type().is_ok_and(|ft| ft.is_dir());
            match (a_is_dir, b_is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.file_name().cmp(&b.file_name()),
            }
        });
        for item in items {
            let path = item.path();
            let mut entry = FileEntry::new(path.clone());
            if entry.is_dir {
                entry.children = Self::scan_dir(&path, ignore);
            }
            entries.push(entry);
        }
        entries
    }
    /// Get highlight spans for a line in the active buffer.
    pub fn highlight_line(&self, line: &str) -> Vec<meow_core::HighlightSpan> {
        let lang = self
            .active_buffer()
            .map(|b| b.language)
            .unwrap_or(Language::PlainText);
        self.highlighter.highlight_line(lang, line)
    }
}
impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}
