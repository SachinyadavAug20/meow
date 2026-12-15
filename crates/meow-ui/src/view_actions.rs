use crate::view::EditorView;
use gpui::Context;
use meow_core::Mode;
use meow_engine::explorer::{ExplorerAction, FileExplorer};
use meow_engine::grep::LiveGrep;
use std::env;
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
        // Reset vertical scroll so the newly opened file starts at line 1;
        // the ShapedLineCache is invalidated automatically on the next render
        // because `sync` keys on `buffer_id`.
        self.session.workspace.scroll_top = 0;
        // Always land in Normal mode focused on the editor after opening a file.
        self.session.vim.mode = Mode::Normal;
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
    pub(crate) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        // Keep the Home Screen visible when toggling from the Home Screen;
        // the main panel shows the home screen whenever active_buffer() is None.
        self.session.workspace.toggle_sidebar();
        // Eagerly initialize the explorer when the sidebar is opened so clicks
        // work immediately without needing `Ctrl+f`.
        if self.session.workspace.sidebar_open
            && self.session.explorer.is_none()
            && let Some(root) = self.session.workspace.root_dir.as_deref()
        {
            self.session.explorer = Some(FileExplorer::new(root));
        }
        cx.notify();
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

    /// Apply a one-off QA action requested via the `MEOW_QA_ACTION` env var.
    ///
    /// Only active when `MEOW_QA_ACTION` is set; zero overhead in normal usage.
    pub(crate) fn apply_qa_action(&mut self, cx: &mut Context<Self>) {
        let Ok(action) = env::var("MEOW_QA_ACTION") else {
            return;
        };
        match action.as_str() {
            "explorer" => {
                self.session.workspace.toggle_sidebar();
            }
            "fuzzy" => {
                self.session.workspace.home_screen = false;
                self.session.vim.mode = Mode::FilePicker;
            }
            "grep" => {
                self.session.workspace.home_screen = false;
                self.session.vim.mode = Mode::LiveGrep;
                if self.session.grep.is_none() {
                    let root_dir = self
                        .session
                        .workspace
                        .root_dir
                        .as_deref()
                        .unwrap_or(std::path::Path::new(""));
                    self.session.grep = Some(LiveGrep::new(root_dir));
                }
                if let Some(g) = self.session.grep.as_mut() {
                    g.set_query("fn ".to_string());
                }
                let query = self
                    .session
                    .grep
                    .as_ref()
                    .map(|g| g.query.clone())
                    .unwrap_or_default();
                let root_dir = self.session.workspace.root_dir.clone().unwrap_or_default();
                cx.spawn(async move |this, cx| {
                    let grep = cx
                        .background_executor()
                        .spawn(async move {
                            let mut grep = LiveGrep::new(&root_dir);
                            grep.set_query(query);
                            grep.search();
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
            "tutor" => {
                self.open_tutor_buffer(cx);
            }
            "visual_line" => {
                self.session.vim.mode = Mode::VisualLine;
                if let Some(buf) = self.session.workspace.active_buffer() {
                    let pos = buf.cursor_position();
                    let start = meow_core::Position {
                        line: pos.line,
                        col: 0,
                    };
                    let end_line = (pos.line + 6).min(buf.line_count().saturating_sub(1));
                    let end_col = if end_line < buf.line_count() {
                        0
                    } else {
                        buf.line_len(end_line).unwrap_or(0)
                    };
                    self.session.selection = meow_core::Selection::new(
                        start,
                        meow_core::Position {
                            line: end_line,
                            col: end_col,
                        },
                    );
                    if let Some(b) = self.session.workspace.active_buffer_mut() {
                        b.set_cursor_position(meow_core::Position {
                            line: end_line,
                            col: end_col,
                        });
                    }
                    self.sync_scroll(end_line);
                }
            }
            _ => {}
        }
        cx.notify();
    }
}
