use crate::{
    BufferId, MoveDirection, Position,
    buffer_kind::{BufferKind, PreviewMode},
    language::Language,
    undo::{UndoStack, UndoTransaction},
};
use ropey::Rope;
use std::path::PathBuf;
use std::time::SystemTime;

/// A text buffer backed by `ropey::Rope`, with undo/redo history.
///
/// All positions are UTF-8 character-based (not byte-based).
pub struct Buffer {
    pub id: BufferId,
    pub path: Option<PathBuf>,
    pub language: Language,
    pub kind: BufferKind,
    pub preview_mode: PreviewMode,
    pub rope: Rope,
    pub dirty: bool,
    pub cursor: Position,
    /// Optional override for the buffer's tab/display title. When `Some`,
    /// `title()` returns this instead of the file name (used for the `Tutor`
    /// and `Help` buffers so they don't show as `"scratch"`).
    pub display_title: Option<String>,
    pub revision: usize,
    pub undo_stack: UndoStack,
    pub redo_stack: UndoStack,
    /// Revision at the last successful `save()`; `dirty` is derived from
    /// `revision != saved_revision`. Updated to `self.revision` on every save.
    pub saved_revision: usize,
    /// Depth of nested transaction blocks. When `> 0`, mutations accumulate
    /// into `active_tx` instead of being pushed to `undo_stack` individually.
    pub tx_depth: usize,
    /// The transaction currently being built, when `tx_depth > 0`. Captures
    /// `cursor_before` and `rev_before` at `begin_transaction` time.
    pub active_tx: Option<UndoTransaction>,
    /// Snapshot of the current line's original text before the most recent
    /// edits on that line, used by `U` (line undo). `None` when no edits have
    /// been made to the current line since the last `U` or since the snapshot
    /// was consumed.
    pub line_undo_original: Option<(usize, String)>,
    /// Last-known disk modification time, captured on open/save.
    pub disk_mtime: Option<SystemTime>,
    /// Last-known disk byte length, captured on open/save.
    pub disk_len: Option<u64>,
}

impl Buffer {
    /// Create an empty scratch buffer.
    pub fn empty() -> Self {
        Self {
            id: BufferId::next(),
            path: None,
            language: Language::PlainText,
            kind: BufferKind::Text,
            preview_mode: PreviewMode::Code,
            rope: Rope::new(),
            dirty: false,
            cursor: Position::origin(),
            display_title: None,
            revision: 0,
            undo_stack: UndoStack::default(),
            redo_stack: UndoStack::default(),
            saved_revision: 0,
            disk_mtime: None,
            disk_len: None,
            tx_depth: 0,
            active_tx: None,
            line_undo_original: None,
        }
    }

    /// Create a buffer from a file path, reading its contents.
    ///
    /// Classification happens by extension *first* (via [`BufferKind::from_path`]
    ///), so image/PDF/binary files never undergo UTF-8 decoding. Text, Markdown,
    /// Mermaid, and SVG files are read as UTF-8 and demoted to `Binary` if they
    /// contain NUL bytes or invalid UTF-8.
    pub fn from_file(path: &std::path::Path) -> Result<Self, std::io::Error> {
        let kind = BufferKind::from_path(path);
        // Capture on-disk mtime/length so `disk_changed()` is accurate at open;
        // without it a dirty freshly-opened buffer spuriously opens `ExternalConflict`.
        let metadata = std::fs::metadata(path).ok();
        let disk_mtime = metadata.as_ref().and_then(|m| m.modified().ok());
        let disk_len = metadata.as_ref().map(|m| m.len());

        // Non-text kinds: never attempt UTF-8 decode — they keep an empty rope
        // and are rendered by dedicated preview components in `meow-ui`.
        // SVG is the exception: it is loaded as text so its XML source can be
        // edited in Code mode and shown side-by-side in Split mode.
        if !kind.is_editable() && kind != BufferKind::Svg {
            return Ok(Self {
                id: BufferId::next(),
                path: Some(path.to_path_buf()),
                language: Language::from_path(path),
                kind,
                preview_mode: kind.default_preview_mode(),
                rope: Rope::new(),
                dirty: false,
                cursor: Position::origin(),
                display_title: None,
                revision: 0,
                undo_stack: UndoStack::default(),
                redo_stack: UndoStack::default(),
                saved_revision: 0,
                disk_mtime,
                disk_len,
                tx_depth: 0,
                active_tx: None,
                line_undo_original: None,
            });
        }

        // Text / Markdown / Mermaid / SVG: read as UTF-8, demote to Binary on
        // failure. SVG keeps its XML source in the rope so Code mode can render
        // it as an editable canvas and Split mode can show source + preview.
        let bytes = std::fs::read(path)?;
        match String::from_utf8(bytes) {
            Ok(text) => {
                let language = Language::from_path(path);
                Ok(Self {
                    id: BufferId::next(),
                    path: Some(path.to_path_buf()),
                    language,
                    kind,
                    preview_mode: kind.default_preview_mode(),
                    rope: Rope::from_str(&text),
                    dirty: false,
                    cursor: Position::origin(),
                    display_title: None,
                    revision: 0,
                    undo_stack: UndoStack::default(),
                    redo_stack: UndoStack::default(),
                    saved_revision: 0,
                    disk_mtime: None,
                    disk_len: None,
                    tx_depth: 0,
                    active_tx: None,
                    line_undo_original: None,
                })
            }
            Err(_) => {
                // Non-UTF-8 text-classified file: demote to Binary with the
                // Binary preview mode (not the original kind's preview mode).
                let bin = BufferKind::Binary;
                Ok(Self {
                    id: BufferId::next(),
                    path: Some(path.to_path_buf()),
                    language: Language::PlainText,
                    kind: bin,
                    preview_mode: bin.default_preview_mode(),
                    rope: Rope::new(),
                    dirty: false,
                    cursor: Position::origin(),
                    display_title: None,
                    revision: 0,
                    undo_stack: UndoStack::default(),
                    redo_stack: UndoStack::default(),
                    saved_revision: 0,
                    disk_mtime: None,
                    disk_len: None,
                    tx_depth: 0,
                    active_tx: None,
                    line_undo_original: None,
                })
            }
        }
    }

    pub fn title(&self) -> &str {
        self.display_title
            .as_deref()
            .or_else(|| {
                self.path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
            })
            .unwrap_or("scratch")
    }

    pub fn line_count(&self) -> usize {
        crate::buffer_cursor::line_count(self)
    }

    pub fn line_str(&self, line: usize) -> Option<String> {
        crate::buffer_cursor::line_str(self, line)
    }

    /// Returns the character length of `line` (excluding trailing newline / carriage return).
    pub fn line_len(&self, line: usize) -> Option<usize> {
        crate::buffer_cursor::line_len(self, line)
    }

    /// Convert a `Position` to a rope char index.
    pub fn pos_to_char(&self, pos: Position) -> usize {
        let clamped = self.clamp_pos(pos, false);
        self.rope.line_to_char(clamped.line) + clamped.col
    }

    /// Convert a `Position` to a rope char index, allowing `col == line_len`
    /// (inclusive end of line, i.e. the newline / start of the next line).
    pub fn pos_to_char_inclusive(&self, pos: Position) -> usize {
        let clamped = self.clamp_pos(pos, true);
        self.rope.line_to_char(clamped.line) + clamped.col
    }

    /// Convert a rope char index to a `Position`.
    pub fn char_to_pos(&self, char_idx: usize) -> Position {
        let char_idx = char_idx.min(self.rope.len_chars());
        let line = self.rope.char_to_line(char_idx);
        let line_start = self.rope.line_to_char(line);
        let col = char_idx - line_start;
        Position { line, col }
    }

    /// Clamp a position to valid document bounds.
    ///
    /// If `inclusive_eol` is true, `col` may equal `line_len(line)` (end of line).
    /// Otherwise, `col` is clamped to `line_len(line).saturating_sub(1)` (last char).
    pub fn clamp_pos(&self, mut pos: Position, inclusive_eol: bool) -> Position {
        let line_count = self.line_count();
        if line_count == 0 {
            return Position { line: 0, col: 0 };
        }
        pos.line = pos.line.min(line_count - 1);
        let line_len = self.line_len(pos.line).unwrap_or(0);
        let max_col = if inclusive_eol {
            line_len
        } else {
            line_len.saturating_sub(1)
        };
        pos.col = pos.col.min(max_col);
        pos
    }

    /// Move `pos` one step in `direction`, clamping to document bounds.
    pub fn move_cursor(&self, pos: Position, direction: MoveDirection) -> Position {
        crate::buffer_cursor::move_cursor(self, pos, direction)
    }

    pub fn cursor_position(&self) -> Position {
        self.cursor
    }

    /// Set the cursor position, clamped to valid document bounds (inclusive EOL).
    pub fn set_cursor_position(&mut self, pos: Position) {
        self.cursor = self.clamp_pos(pos, true);
    }

    /// Returns the text between two positions, in document order.
    pub fn text_between(&self, start: Position, end: Position) -> String {
        let lo = self
            .pos_to_char_inclusive(start)
            .min(self.pos_to_char_inclusive(end));
        let hi = self
            .pos_to_char_inclusive(end)
            .max(self.pos_to_char_inclusive(start));
        self.rope
            .get_slice(lo..hi)
            .map_or(String::new(), |s| s.to_string())
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    /// Record the disk modification time for change detection.
    pub fn set_disk_mtime(&mut self, mtime: SystemTime) {
        self.disk_mtime = Some(mtime);
    }

    /// Record the disk byte length for change detection.
    pub fn set_disk_len(&mut self, len: u64) {
        self.disk_len = Some(len);
    }

    /// Check if the file on disk has changed since we last recorded mtime/length.
    pub fn disk_changed(&self) -> bool {
        let Some(path) = &self.path else {
            return false;
        };
        let Ok(metadata) = std::fs::metadata(path) else {
            return false;
        };
        let mtime_changed = self
            .disk_mtime
            .is_none_or(|m| metadata.modified().ok() != Some(m));
        let len_changed = self.disk_len != Some(metadata.len());
        mtime_changed || len_changed
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Self::empty()
    }
}
