//! `BufferSnapshot` — a snapshot of the active buffer's visible viewport,
//! captured for rendering. Kept separate from `view.rs` to stay under the
//! 300 LOC cap.

use meow_core::{BufferId, Language, Position};

/// Snapshot of the active buffer's visible viewport, captured for rendering.
pub(crate) struct BufferSnapshot {
    pub title: String,
    pub language_str: String,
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
