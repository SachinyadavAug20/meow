use crate::{Buffer, Position};

impl Buffer {
    /// Begin an insert-mode undo session. Subsequent buffer mutations are
    /// accumulated into a single undo record until `end_insert_session` is
    /// called.
    pub fn begin_insert_session(&mut self) {
        self.insert_session = true;
        self.session_start = self.pos_to_char_inclusive(self.cursor);
        self.session_inserted = String::new();
        self.session_removed = String::new();
    }

    /// End the current insert session, pushing one merged undo record for all
    /// mutations that happened during it. Returns the current cursor position.
    ///
    /// The merged record is clamped to valid buffer bounds so `undo`/`redo` can
    /// never panic on a char-range-out-of-bounds, even when the session
    /// interleaved inserts with deletes (backspace) at a moving cursor.
    pub fn end_insert_session(&mut self) -> Option<Position> {
        if !self.insert_session {
            return Some(self.cursor);
        }
        self.insert_session = false;
        let len = self.rope.len_chars();
        let char_start = self.session_start.min(len);
        let inserted_len = self.session_inserted.chars().count();
        let char_end = char_start + inserted_len.min(len.saturating_sub(char_start));
        if !self.session_inserted.is_empty() || !self.session_removed.is_empty() {
            let inserted = std::mem::take(&mut self.session_inserted);
            let removed = std::mem::take(&mut self.session_removed);
            // Truncate `inserted` to what actually fits in the buffer so undo's
            // removal stays in bounds.
            let inserted: String = inserted.chars().take(char_end - char_start).collect();
            self.push_edit(crate::undo::EditRecord {
                char_start,
                char_end,
                inserted,
                removed,
                cursor: self.cursor,
            });
        } else {
            self.session_inserted = String::new();
            self.session_removed = String::new();
        }
        Some(self.cursor)
    }
}
