use crate::{EditRecord, Position};

use super::Buffer;

impl Buffer {
    /// Save a snapshot of the current line's original text before the first
    /// edit on that line, so `U` can restore it. Call before any line
    /// modification.
    fn save_line_undo_snapshot(&mut self) {
        if self.line_undo_original.is_none()
            || self.line_undo_original.as_ref().unwrap().0 != self.cursor.line
        {
            let line_text = self.line_str(self.cursor.line).unwrap_or_default();
            self.line_undo_original = Some((self.cursor.line, line_text));
        }
    }
    /// Insert a character at `pos`, moving the cursor after it.
    pub fn insert_char(&mut self, pos: Position, ch: char) -> Position {
        self.save_line_undo_snapshot();
        let char_idx = self.pos_to_char(pos);
        self.rope.insert_char(char_idx, ch);
        self.dirty = true;
        self.revision += 1;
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
        self.save_line_undo_snapshot();
        let char_idx = self.pos_to_char_inclusive(pos);
        self.rope.insert(char_idx, s);
        self.dirty = true;
        self.revision += 1;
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
        self.save_line_undo_snapshot();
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
        self.revision += 1;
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
        self.save_line_undo_snapshot();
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
        self.revision += 1;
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
        self.revision += 1;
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
        self.revision += 1;
        self.cursor = self.char_to_pos(char_start + inserted_len);
        Some(self.cursor)
    }

    /// `U` (Line Undo): restore the current line to its state before the most
    /// recent edits on that line. Creates an undo record so `u` can undo `U`.
    /// Returns the new cursor position.
    pub fn line_undo(&mut self) -> Option<Position> {
        let line = self.cursor.line;
        let (_snap_line, snap_text) = match self.line_undo_original.take() {
            Some(s) if s.0 == line => s,
            _ => return Some(self.cursor), // no snapshot for this line
        };
        let line_len = self.line_len(line).unwrap_or(0);
        if line_len == 0 && snap_text.is_empty() {
            return Some(self.cursor);
        }
        // Replace the entire current line with the snapshot text.
        let start_char = self.pos_to_char(Position { line, col: 0 });
        let end_char = self.pos_to_char_inclusive(Position {
            line,
            col: line_len,
        });
        let removed: String = self
            .rope
            .get_slice(start_char..end_char)
            .map_or(String::new(), |s| s.to_string());
        self.rope.remove(start_char..end_char);
        self.rope.insert(start_char, &snap_text);
        self.dirty = true;
        self.revision += 1;
        // Push an undo record so `u` can undo the `U`.
        self.push_edit(EditRecord {
            char_start: start_char,
            char_end: end_char,
            inserted: snap_text,
            removed,
            cursor: self.cursor,
        });
        self.cursor = self.char_to_pos(start_char);
        Some(self.cursor)
    }
}
