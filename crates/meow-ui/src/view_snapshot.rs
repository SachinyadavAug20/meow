//! `BufferSnapshot` — a snapshot of the active buffer's visible viewport,
//! captured for rendering. Kept separate from `view.rs` to stay under the
//! 300 LOC cap.

use crate::view::EditorView;
use gpui::Window;
use meow_core::{BufferId, Language, Position};

/// Snapshot of the active buffer's visible viewport, captured for rendering.
pub(crate) struct BufferSnapshot {
    pub title: String,
    pub cursor_pos: Position,
    pub dirty: bool,
    pub buffer_id: BufferId,
    pub revision: usize,
    pub language: Language,
    pub kind: meow_core::buffer_kind::BufferKind,
    pub preview_mode: meow_core::buffer_kind::PreviewMode,
    pub line_count: usize,
    pub visible_texts: Vec<(usize, String)>,
}

impl EditorView {
    /// Capture a snapshot of the active buffer's visible viewport for rendering.
    ///
    /// Copies out buffer data under a temporary borrow; the owned snapshot frees
    /// `self` for mutable cache borrows during rendering.
    pub(crate) fn snapshot(&self, _window: &mut Window) -> Option<BufferSnapshot> {
        let buf = self.get_buffer()?;
        let scroll_top = self.session.workspace.scroll_top;
        let line_count = buf.line_count();
        let visible_texts: Vec<(usize, String)> = (0..self.screen_rows)
            .map(|i| scroll_top + i)
            .take_while(|&row| row < line_count)
            .map(|row| (row, buf.line_str(row).unwrap_or_default()))
            .collect();
        Some(BufferSnapshot {
            title: buf.title().to_string(),
            cursor_pos: buf.cursor_position(),
            dirty: buf.dirty,
            buffer_id: buf.id,
            revision: buf.revision,
            language: buf.language,
            kind: buf.kind,
            preview_mode: buf.preview_mode,
            line_count,
            visible_texts,
        })
    }
}
