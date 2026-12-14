use crate::{canvas_painting, keymap::to_key_input, tab_bar, theme::Theme};
use canvas_painting::LINE_NUMBER_WIDTH;
use gpui::{App, Context, FocusHandle, Focusable, MouseButton, Window};
use meow_core::{Buffer, BufferId, Mode, Position, Selection};
use meow_engine::{EditorSession, workspace::Workspace};
use std::path::PathBuf;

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
}

impl Focusable for EditorView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EditorView {
    pub fn new(workspace: Workspace, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        cx.activate(true);
        Self {
            session: EditorSession::new(workspace),
            theme: Theme::dark(),
            focus_handle,
            focused: false,
            cell_w: 8.0,
            cell_h: 16.0,
            screen_rows: 30,
            canvas_origin_x: 0.0,
            syntax_cache: SyntaxCache::new(),
        }
    }

    pub(crate) fn get_buffer(&self) -> &Buffer {
        self.session
            .workspace
            .active_buffer()
            .expect("no active buffer")
    }

    fn sync_scroll(&mut self, cursor_line: usize) {
        let line_count = {
            let buf = self.get_buffer();
            buf.line_count()
        };
        let screen_rows = self.screen_rows;
        let top = &mut self.session.workspace.scroll_top;
        *top = meow_core::compute_scroll_top(cursor_line, *top, screen_rows, line_count);
    }

    /// Auto-pan horizontally so the cursor stays visible with a 4-col margin.
    /// Called after every cursor move.
    fn sync_horizontal_scroll(&mut self, cursor_line: usize, cursor_col: usize, canvas_width: f32) {
        let buf = self.get_buffer();
        let line_len = buf.line_len(cursor_line).unwrap_or(0);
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

    pub(crate) fn handle_key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(key_input) = to_key_input(event) {
            let outcome = self.session.handle_key(key_input.to_core_key());
            if outcome.quit {
                cx.quit();
            }
            if let Some(buf) = self.session.workspace.active_buffer() {
                let pos = buf.cursor_position();
                self.sync_scroll(pos.line);
                let canvas_w = _window.bounds().size.width.to_f64() as f32 - self.canvas_origin_x;
                self.sync_horizontal_scroll(pos.line, pos.col, canvas_w);
            }
            if let Some(text) = outcome.clipboard_write {
                // TODO: write to GPUI system clipboard when available.
                let _ = text;
            }
        }
        cx.notify();
    }

    pub(crate) fn handle_scroll_wheel(
        &mut self,
        event: &gpui::ScrollWheelEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let delta = event.delta.pixel_delta(gpui::px(14.0));
        let shift = event.modifiers.shift;

        // Horizontal scroll (Shift + wheel, or x delta).
        let dx = delta.x.to_f64();
        if dx.abs() >= 1.0 || shift {
            let cols = if dx.abs() >= 1.0 {
                if dx > 0.0 { 3 } else { -3 }
            } else if shift && delta.y.to_f64().abs() >= 1.0 {
                // Shift + vertical wheel → horizontal scroll
                if delta.y.to_f64() > 0.0 { 3 } else { -3 }
            } else {
                0
            };
            self.session.workspace.scroll_left = self
                .session
                .workspace
                .scroll_left
                .saturating_add_signed(cols);
            cx.notify();
            return;
        }

        // Vertical scroll.
        if delta.y.to_f64().abs() < 1.0 {
            return;
        }
        self.session.workspace.scroll_top = self
            .session
            .workspace
            .scroll_top
            .saturating_add_signed(if delta.y.to_f64() > 0.0 { 3 } else { -3 });
        cx.notify();
    }

    pub(crate) fn handle_mouse_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != MouseButton::Left {
            return;
        }
        let canvas_x = event.position.x.to_f64() as f32 - self.canvas_origin_x;
        if canvas_x < 0.0 {
            return;
        }
        let canvas_y = event.position.y.to_f64() as f32 - tab_bar::TAB_BAR_HEIGHT;
        let line = (self.session.workspace.scroll_top as f32 + canvas_y / self.cell_h) as usize;
        let col = if canvas_x <= LINE_NUMBER_WIDTH {
            0
        } else {
            ((canvas_x - LINE_NUMBER_WIDTH) / self.cell_w) as usize
        };
        let pos = self.get_buffer().clamp_pos(Position { line, col }, true);
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(pos);
        }
        self.session.selection = Selection::caret(pos);
        self.session.vim.mode = Mode::Normal;
        cx.notify();
    }

    pub(crate) fn switch_buffer(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.session.workspace.buffers.len() {
            self.session.workspace.active_buffer = idx;
            cx.notify();
        }
    }

    pub(crate) fn open_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.session.workspace.open_file(&path);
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
        self.session.workspace.open_file(&path);
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(Position { line, col });
        }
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
