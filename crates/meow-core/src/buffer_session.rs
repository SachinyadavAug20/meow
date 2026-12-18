use crate::{Buffer, Position};

impl Buffer {
    /// Begin a nestable undo transaction. All buffer mutations between this
    /// and the matching `commit_transaction` are grouped into a single atomic
    /// undo step. Call before entering Insert/Replace mode or before any
    /// compound edit (e.g. `o`/`O` inserting a newline + indent, `ciw`
    /// deleting + inserting).
    pub fn begin_insert_session(&mut self) {
        self.begin_transaction();
    }

    /// Commit the current insert/edit session. If any edits were recorded,
    /// pushes one `UndoTransaction` to the undo stack; if none (e.g. `i` then
    /// `Esc`), pushes nothing. Called on `Esc`/`Ctrl-[`/`Ctrl-c`, buffer
    /// switch, save, or focus loss.
    pub fn end_insert_session(&mut self) -> Option<Position> {
        self.commit_transaction();
        Some(self.cursor)
    }
}
