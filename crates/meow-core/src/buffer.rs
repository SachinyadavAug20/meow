use crate::{
    BufferId, MoveDirection, Position,
    language::Language,
    undo::{EditRecord, UndoStack},
};
use ropey::Rope;
use std::path::PathBuf;

/// A text buffer backed by `ropey::Rope`, with undo/redo history.
///
/// All positions are UTF-8 character-based (not byte-based).
pub struct Buffer {
    pub id: BufferId,
    pub path: Option<PathBuf>,
    pub language: Language,
    pub rope: Rope,
    pub dirty: bool,
    pub cursor: Position,
    pub undo_stack: UndoStack,
    pub redo_stack: UndoStack,
    /// While true, buffer mutations are accumulated into a single undo record
    /// instead of being pushed individually (insert-mode sessions).
    pub insert_session: bool,
    /// Character index where the current insert session began.
    pub session_start: usize,
    /// Text inserted during the current insert session, in order.
    pub session_inserted: String,
    /// Text removed during the current insert session, in order.
    pub session_removed: String,
}

impl Buffer {
    /// Create an empty scratch buffer.
    pub fn empty() -> Self {
        Self {
            id: BufferId::next(),
            path: None,
            language: Language::PlainText,
            rope: Rope::new(),
            dirty: false,
            cursor: Position::origin(),
            undo_stack: UndoStack::default(),
            redo_stack: UndoStack::default(),
            insert_session: false,
            session_start: 0,
            session_inserted: String::new(),
            session_removed: String::new(),
        }
    }

    /// Create a buffer from a file path, reading its contents.
    pub fn from_file(path: &std::path::Path) -> Result<Self, std::io::Error> {
        let rope = Rope::from_reader(std::fs::File::open(path)?)
            .map_err(|e| std::io::Error::other(format!("rope error: {e}")))?;
        let language = Language::from_path(path);
        Ok(Self {
            id: BufferId::next(),
            path: Some(path.to_path_buf()),
            language,
            rope,
            dirty: false,
            cursor: Position::origin(),
            undo_stack: UndoStack::default(),
            redo_stack: UndoStack::default(),
            insert_session: false,
            session_start: 0,
            session_inserted: String::new(),
            session_removed: String::new(),
        })
    }

    pub fn title(&self) -> &str {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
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

    /// Insert a character at `pos`, moving the cursor after it.
    pub fn insert_char(&mut self, pos: Position, ch: char) -> Position {
        let char_idx = self.pos_to_char(pos);
        self.rope.insert_char(char_idx, ch);
        self.dirty = true;
        self.cursor = self.char_to_pos(char_idx + 1);
        self.push_edit(EditRecord {
            char_start: char_idx,
            char_end: char_idx,
            inserted: ch.to_string(),
            removed: String::new(),
            cursor: self.cursor,
        });
        self.cursor
    }

    /// Insert a string at `pos`, moving the cursor after it.
    pub fn insert_str(&mut self, pos: Position, s: &str) -> Position {
        let char_idx = self.pos_to_char_inclusive(pos);
        self.rope.insert(char_idx, s);
        self.dirty = true;
        let end = char_idx + s.chars().count();
        self.cursor = self.char_to_pos(end);
        if self.insert_session {
            self.session_inserted.push_str(s);
            self.session_start = self.session_start.min(char_idx);
        } else {
            self.push_edit(EditRecord {
                char_start: char_idx,
                char_end: char_idx,
                inserted: s.to_string(),
                removed: String::new(),
                cursor: self.cursor,
            });
        }
        self.cursor
    }

    /// Delete characters in `char_start..char_end`.
    pub fn delete_range(&mut self, char_start: usize, char_end: usize) -> Position {
        let char_start = char_start.min(self.rope.len_chars());
        let char_end = char_end.min(self.rope.len_chars());
        if char_start >= char_end {
            self.cursor = self.char_to_pos(char_start);
            return self.cursor;
        }
        let removed: String = self
            .rope
            .get_slice(char_start..char_end)
            .map_or(String::new(), |s| s.to_string());
        self.rope.remove(char_start..char_end);
        self.dirty = true;
        self.cursor = self.char_to_pos(char_start);
        if self.insert_session {
            self.session_removed.push_str(&removed);
            self.session_start = self.session_start.min(char_start);
        } else {
            self.push_edit(EditRecord {
                char_start,
                char_end,
                inserted: String::new(),
                removed,
                cursor: self.cursor,
            });
        }
        self.cursor
    }

    /// Replace `char_start..char_end` with `s`.
    pub fn replace_range(&mut self, char_start: usize, char_end: usize, s: &str) -> Position {
        let char_start = char_start.min(self.rope.len_chars());
        let char_end = char_end.min(self.rope.len_chars());
        let removed: String = if char_start < char_end {
            self.rope
                .get_slice(char_start..char_end)
                .map_or(String::new(), |s| s.to_string())
        } else {
            String::new()
        };
        self.rope.remove(char_start..char_end);
        self.rope.insert(char_start, s);
        self.dirty = true;
        let end = char_start + s.chars().count();
        self.cursor = self.char_to_pos(end);
        self.push_edit(EditRecord {
            char_start,
            char_end,
            inserted: s.to_string(),
            removed,
            cursor: self.cursor,
        });
        self.cursor
    }

    /// Undo the last edit, returning the new cursor position if any.
    pub fn undo(&mut self) -> Option<Position> {
        let record = self.undo_stack.pop()?;
        // Apply the inverse: re-insert removed text, remove inserted text.
        let char_start = record.char_start;
        // First remove inserted text (which was inserted at char_start)
        if !record.inserted.is_empty() {
            let inserted_len = record.inserted.chars().count();
            self.rope.remove(char_start..char_start + inserted_len);
        }
        // Then insert removed text at char_start
        if !record.removed.is_empty() {
            self.rope.insert(char_start, &record.removed);
        }
        self.redo_stack.push(record);
        self.dirty = true;
        self.cursor = self.char_to_pos(char_start);
        Some(self.cursor)
    }

    /// Redo the last undone edit.
    pub fn redo(&mut self) -> Option<Position> {
        let record = self.redo_stack.pop()?;
        let char_start = record.char_start;
        let removed_len = record.removed.chars().count();
        let inserted_len = record.inserted.chars().count();
        self.rope.remove(char_start..char_start + removed_len);
        self.rope.insert(char_start, &record.inserted);
        self.undo_stack.push(record);
        self.dirty = true;
        self.cursor = self.char_to_pos(char_start + inserted_len);
        Some(self.cursor)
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
}

impl Default for Buffer {
    fn default() -> Self {
        Self::empty()
    }
}
