use crate::{canvas_cache::ShapedLineCache, home_cat::HomeCatAnimation, theme::Theme};
use gpui::{App, Context, FocusHandle, Focusable};
use meow_core::{Buffer, BufferId};
use meow_engine::{EditorSession, workspace::Workspace};

/// Cache of syntax-highlighted lines for the active buffer.
///
/// Keyed by (buffer_id, revision) so unchanged lines are never re-tokenized
/// during cursor moves, scrolling, or window repaints.
pub(crate) struct SyntaxCache {
    buffer_id: BufferId,
    revision: usize,
    /// Per-line (text, spans) for every line in the buffer.
    lines: Vec<(String, Vec<meow_core::HighlightSpan>)>,
}

impl SyntaxCache {
    fn new() -> Self {
        Self {
            buffer_id: BufferId(0),
            revision: 0,
            lines: Vec::new(),
        }
    }

    /// Returns the cached highlighted lines, rebuilding if the buffer changed.
    /// `line_texts` must contain the text of every line (index = line number).
    pub(crate) fn get_or_rebuild(
        &mut self,
        buffer_id: BufferId,
        revision: usize,
        language: meow_core::Language,
        line_texts: &[String],
        highlighter: &meow_engine::syntax::Highlighter,
    ) -> &[(String, Vec<meow_core::HighlightSpan>)] {
        if self.buffer_id != buffer_id || self.revision != revision {
            self.buffer_id = buffer_id;
            self.revision = revision;
            self.lines = line_texts
                .iter()
                .map(|line_str| {
                    let spans = highlighter.highlight_line(language, line_str);
                    (line_str.clone(), spans)
                })
                .collect();
        }
        &self.lines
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
    /// Syntax highlight cache to avoid re-tokenizing unchanged lines.
    pub(crate) syntax_cache: SyntaxCache,
    /// Shaped-line cache to avoid re-shaping unchanged visible lines.
    pub(crate) shaped_line_cache: ShapedLineCache,
    /// Animated home-screen cat state (only advances while home screen is visible).
    pub(crate) home_cat: HomeCatAnimation,
    /// Last text written to the OS clipboard, used to avoid redundant writes
    /// and to detect when the external clipboard has newer content.
    pub(crate) last_clipboard_write: Option<String>,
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
        Self {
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
            home_cat: HomeCatAnimation::default(),
            last_clipboard_write: None,
        }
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
