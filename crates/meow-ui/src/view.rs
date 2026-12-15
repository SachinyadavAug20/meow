use crate::{canvas_cache::ShapedLineCache, syntax_cache::SyntaxCache, theme::Theme};
use gpui::{App, Context, FocusHandle, Focusable};
use meow_core::{Buffer, BufferId, Mode, Position, Selection};
use meow_engine::{EditorSession, grep::LiveGrep, workspace::Workspace};

/// Cache of the search match count annotation `[current/total]`.
///
/// Keyed by `(buffer_id, revision, pattern, cursor_line, cursor_col)` so
/// rendering during an active search never re-scans the whole file unless one
/// of those changes.
pub(crate) struct SearchMatchCache {
    buffer_id: BufferId,
    revision: usize,
    pattern: String,
    cursor_line: usize,
    cursor_col: usize,
    info: Option<String>,
}

impl SearchMatchCache {
    pub(crate) fn new() -> Self {
        Self {
            buffer_id: BufferId(0),
            revision: 0,
            pattern: String::new(),
            cursor_line: 0,
            cursor_col: 0,
            info: None,
        }
    }

    /// Returns the cached annotation if the key matches, otherwise `None`.
    pub(crate) fn get(
        &self,
        buffer_id: BufferId,
        revision: usize,
        pattern: &str,
        cursor_line: usize,
        cursor_col: usize,
    ) -> Option<&str> {
        if self.buffer_id == buffer_id
            && self.revision == revision
            && self.pattern == pattern
            && self.cursor_line == cursor_line
            && self.cursor_col == cursor_col
        {
            self.info.as_deref()
        } else {
            None
        }
    }

    /// Store the computed annotation for the current key.
    pub(crate) fn set(
        &mut self,
        buffer_id: BufferId,
        revision: usize,
        pattern: String,
        cursor_line: usize,
        cursor_col: usize,
        info: Option<String>,
    ) {
        self.buffer_id = buffer_id;
        self.revision = revision;
        self.pattern = pattern;
        self.cursor_line = cursor_line;
        self.cursor_col = cursor_col;
        self.info = info;
    }
}

pub struct EditorView {
    pub(crate) session: EditorSession,
    pub(crate) theme: Theme,
    pub(crate) focus_handle: FocusHandle,
    pub(crate) focused: bool,
    pub(crate) cell_w: f32,
    pub(crate) cell_h: f32,
    pub(crate) screen_rows: usize,
    pub(crate) canvas_origin_x: f32,
    /// Multi-buffer syntax highlight cache: only visible lines are tokenized,
    /// and each buffer's cache persists across renders so tab switches are
    /// zero full-file tokenization.
    pub(crate) syntax_cache: SyntaxCache,
    /// Shaped-line cache to avoid re-shaping unchanged visible lines.
    pub(crate) shaped_line_cache: ShapedLineCache,
    /// Last text written to the OS clipboard, used to avoid redundant writes
    /// and to detect when the external clipboard has newer content.
    pub(crate) last_clipboard_write: Option<String>,
    /// Cache of the search match count annotation `[current/total]`, keyed by
    /// (buffer_id, revision, pattern, cursor_line, cursor_col) so rendering
    /// during an active search never re-scans the whole file needlessly.
    pub(crate) search_match_cache: SearchMatchCache,
}

impl Focusable for EditorView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EditorView {
    pub fn new(workspace: Workspace, theme: Theme, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        cx.activate(true);
        let mut view = Self {
            session: EditorSession::new(workspace),
            theme,
            focus_handle,
            focused: false,
            cell_w: 8.0,
            cell_h: 16.0,
            screen_rows: 30,
            canvas_origin_x: 0.0,
            syntax_cache: SyntaxCache::new(),
            shaped_line_cache: ShapedLineCache::new(),
            last_clipboard_write: None,
            search_match_cache: SearchMatchCache::new(),
        };
        // Deterministic visual-QA trigger: only active when MEOW_QA_ACTION is
        // set (zero overhead in normal usage). Lets the QA harness reach every
        // UI state without flaky OS keyboard injection.
        view.apply_qa_action(cx);
        view
    }

    /// Apply a one-off QA action requested via the `MEOW_QA_ACTION` env var.
    pub(crate) fn apply_qa_action(&mut self, cx: &mut Context<Self>) {
        let Ok(action) = std::env::var("MEOW_QA_ACTION") else {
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
                // Pre-fill the query and kick off the search off the UI thread so
                // the window appears immediately instead of freezing initialization.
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
                            grep.search(); // blocking FS + CPU, off the UI thread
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
                    let start = Position {
                        line: pos.line,
                        col: 0,
                    };
                    let end_line = (pos.line + 6).min(buf.line_count().saturating_sub(1));
                    let end_col = if end_line < buf.line_count() {
                        0
                    } else {
                        buf.line_len(end_line).unwrap_or(0)
                    };
                    self.session.selection = Selection::new(
                        start,
                        Position {
                            line: end_line,
                            col: end_col,
                        },
                    );
                    if let Some(b) = self.session.workspace.active_buffer_mut() {
                        b.set_cursor_position(Position {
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

    pub(crate) fn get_buffer(&self) -> Option<&Buffer> {
        self.session.workspace.active_buffer()
    }

    pub(crate) fn sync_scroll(&mut self, cursor_line: usize) {
        let line_count = self.get_buffer().map(|buf| buf.line_count()).unwrap_or(0);
        let screen_rows = self.screen_rows;
        let top = &mut self.session.workspace.scroll_top;
        *top = meow_core::compute_scroll_top(cursor_line, *top, screen_rows, line_count);
    }

    /// Auto-pan horizontally so the cursor stays visible with a 4-col margin.
    /// Called after every cursor move.
    pub(crate) fn sync_horizontal_scroll(
        &mut self,
        cursor_line: usize,
        cursor_col: usize,
        canvas_width: f32,
    ) {
        let line_len = self
            .get_buffer()
            .map(|buf| buf.line_len(cursor_line).unwrap_or(0))
            .unwrap_or(0);
        let visible_cols = (canvas_width / self.cell_w).max(1.0) as usize;
        let margin = 4usize;
        let scroll_left = &mut self.session.workspace.scroll_left;

        // If cursor is past the right edge, scroll right.
        if cursor_col
            >= scroll_left
                .saturating_add(visible_cols)
                .saturating_sub(margin)
        {
            *scroll_left = cursor_col
                .saturating_sub(visible_cols)
                .saturating_add(margin);
        }
        // If cursor is left of the visible area, scroll left.
        else if cursor_col < *scroll_left {
            *scroll_left = cursor_col;
        }
        // Don't scroll past the end of the line.
        *scroll_left = (*scroll_left).min(line_len);
    }
}

/// Collect all file paths under a file tree entry (recursive).
pub(crate) fn collect_files(entry: &meow_engine::workspace::FileEntry) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if !entry.is_dir {
        out.push(entry.path.clone());
    }
    for child in &entry.children {
        out.extend(collect_files(child));
    }
    out
}
