//! Canvas rendering: editor canvas, text runs, gutter, selection, brackets,
//! indent guides, search highlights, cursor, painting, and word occurrences.

pub mod coordinator;
pub use coordinator::*;

pub mod canvas_brackets;
pub mod canvas_cache;
pub mod canvas_cursor;
pub mod canvas_cursor_paint;
pub mod canvas_diagnostics;
pub mod canvas_editor;
pub mod canvas_gutter;
pub mod canvas_indent;
pub mod canvas_painting;
pub mod canvas_pane;
pub mod canvas_row;
pub mod canvas_search;
pub mod canvas_selection;
pub mod canvas_text;
pub mod canvas_word_occurrences;
