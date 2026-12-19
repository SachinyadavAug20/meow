use crate::{
    Position,
    undo::{AtomicEdit, UndoTransaction},
};

use super::Buffer;

impl Buffer {
    /// Save a snapshot of the current line's original text before the first
    /// edit on that line, so `U` can restore it. Call before any line
    /// modification.
    fn save_line_undo_snapshot(&mut self) {
        if self.line_undo_original.is_none()
            || !matches!(
                self.line_undo_original,
                Some((line, _)) if line == self.cursor.line
            )
        {
            let line_text = self.line_str(self.cursor.line).unwrap_or_default();
            self.line_undo_original = Some((self.cursor.line, line_text));
        }
    }

    /// Begin a nestable transaction block. When `tx_depth` transitions
    /// `0 -> 1`, capture `cursor_before` and `rev_before` into `active_tx`.
    /// Nested calls only increment the depth; the outermost `commit_transaction`
    /// finalizes and pushes the transaction.
    pub fn begin_transaction(&mut self) {
        if self.tx_depth == 0 {
            self.active_tx = Some(UndoTransaction {
                edits: Vec::new(),
                cursor_before: self.cursor,
                cursor_after: self.cursor,
                rev_before: self.revision,
                rev_after: self.revision,
            });
        }
        self.tx_depth += 1;
    }

    /// Commit one level of transaction nesting. When `tx_depth` reaches `0`,
    /// take `active_tx`, stamp `cursor_after` and `rev_after`, clear the redo
    /// stack, push to the undo stack, and update `dirty`. If the transaction
    /// recorded no edits (e.g. `i` then `Esc`), push nothing.
    pub fn commit_transaction(&mut self) {
        if self.tx_depth == 0 {
            return;
        }
        self.tx_depth -= 1;
        if self.tx_depth == 0
            && let Some(mut tx) = self.active_tx.take()
            && !tx.edits.is_empty()
        {
            tx.cursor_after = self.cursor;
            self.revision += 1;
            tx.rev_after = self.revision;
            self.redo_stack.clear();
            self.undo_stack.push(tx);
            self.dirty = self.revision != self.saved_revision;
        }
    }

    /// Record a single atomic edit. If inside a transaction (`tx_depth > 0`),
    /// accumulate it into `active_tx`. Otherwise, immediately push a
    /// single-edit transaction to the undo stack.
    fn record_atomic_edit(&mut self, edit: AtomicEdit) {
        if self.tx_depth > 0 {
            if let Some(tx) = &mut self.active_tx {
                tx.edits.push(edit);
            }
            return;
        }
        let mut tx = UndoTransaction {
            edits: vec![edit],
            cursor_before: self.cursor,
            cursor_after: self.cursor,
            rev_before: self.revision,
            rev_after: self.revision,
        };
        tx.cursor_after = self.cursor;
        self.revision += 1;
        tx.rev_after = self.revision;
        self.redo_stack.clear();
        self.undo_stack.push(tx);
        self.dirty = self.revision != self.saved_revision;
    }

    /// Insert a character at `pos`, moving the cursor after it.
    pub fn insert_char(&mut self, pos: Position, ch: char) -> Position {
        self.save_line_undo_snapshot();
        let char_idx = self.pos_to_char(pos);
        self.rope.insert_char(char_idx, ch);
        self.dirty = true;
        self.revision += 1;
        self.cursor = self.char_to_pos(char_idx + 1);
        self.record_atomic_edit(AtomicEdit {
            char_start: char_idx,
            removed: String::new(),
            inserted: ch.to_string(),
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
        self.record_atomic_edit(AtomicEdit {
            char_start: char_idx,
            removed: String::new(),
            inserted: s.to_string(),
        });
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
        self.record_atomic_edit(AtomicEdit {
            char_start,
            removed,
            inserted: String::new(),
        });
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
        self.record_atomic_edit(AtomicEdit {
            char_start,
            removed,
            inserted: s.to_string(),
        });
        self.cursor
    }

    /// Undo one `UndoTransaction`: pop from the undo stack, apply its edits in
    /// reverse (remove inserted text, re-insert removed text), restore the
    /// pre-edit cursor, push onto the redo stack, and restore the pre-edit
    /// revision. `dirty` is derived from `revision != saved_revision`.
    pub fn undo(&mut self) -> Option<Position> {
        let tx = self.undo_stack.pop()?;
        for edit in tx.edits.iter().rev() {
            let inserted_len = edit.inserted.chars().count();
            let len = self.rope.len_chars();
            let start = edit.char_start.min(len);
            let end = (start + inserted_len).min(len);
            if inserted_len > 0 {
                self.rope.remove(start..end);
            }
            if !edit.removed.is_empty() {
                let insert_at = start.min(self.rope.len_chars());
                self.rope.insert(insert_at, &edit.removed);
            }
        }
        let rev_before = tx.rev_before;
        let cursor_before = tx.cursor_before;
        self.redo_stack.push(tx);
        self.revision = rev_before;
        self.dirty = self.revision != self.saved_revision;
        // `cursor_before` was captured via `set_cursor_position` (inclusive
        // EOL allowed), so restore with `inclusive_eol = true`.
        self.cursor = self.clamp_pos(cursor_before, true);
        Some(self.cursor)
    }

    /// Redo one `UndoTransaction`: pop from the redo stack, apply its edits
    /// forward (remove removed text, insert inserted text), restore the
    /// post-edit cursor, push onto the undo stack, and advance the revision.
    pub fn redo(&mut self) -> Option<Position> {
        let tx = self.redo_stack.pop()?;
        for edit in tx.edits.iter() {
            let removed_len = edit.removed.chars().count();
            let len = self.rope.len_chars();
            let start = edit.char_start.min(len);
            let end = (start + removed_len).min(len);
            if removed_len > 0 {
                self.rope.remove(start..end);
            }
            if !edit.inserted.is_empty() {
                let insert_at = start.min(self.rope.len_chars());
                self.rope.insert(insert_at, &edit.inserted);
            }
        }
        let rev_after = tx.rev_after;
        let cursor_after = tx.cursor_after;
        self.undo_stack.push(tx);
        self.revision = rev_after;
        self.dirty = self.revision != self.saved_revision;
        // `cursor_after` was captured via `set_cursor_position` (inclusive EOL
        // allowed), so restore with `inclusive_eol = true`.
        self.cursor = self.clamp_pos(cursor_after, true);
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
        self.record_atomic_edit(AtomicEdit {
            char_start: start_char,
            removed,
            inserted: snap_text,
        });
        self.cursor = self.char_to_pos(start_char);
        Some(self.cursor)
    }
}
