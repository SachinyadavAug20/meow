use crate::Position;

/// A single atomic edit within a transaction: remove zero or more characters
/// at `char_start` and insert `inserted` text at the same position.
///
/// Applying an atomic edit forward means: delete `removed.len()` chars at
/// `char_start`, then insert `inserted` at `char_start`. Undoing it means the
/// inverse: delete `inserted.len()` chars at `char_start`, then insert
/// `removed` at `char_start`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtomicEdit {
    /// Character index where the edit applies.
    pub char_start: usize,
    /// Text that was removed by this edit (re-inserted on undo).
    pub removed: String,
    /// Text that was inserted by this edit (removed on undo).
    pub inserted: String,
}

/// One atomic undo/redo step: a group of edits applied together, plus the
/// cursor position before and after and the buffer revision before/after.
#[derive(Debug, Clone)]
pub struct UndoTransaction {
    pub edits: Vec<AtomicEdit>,
    pub cursor_before: Position,
    pub cursor_after: Position,
    pub rev_before: usize,
    pub rev_after: usize,
}

#[derive(Debug, Clone, Default)]
pub struct UndoStack(Vec<UndoTransaction>);

impl UndoStack {
    pub(crate) fn push(&mut self, record: UndoTransaction) {
        self.0.push(record);
    }

    pub(crate) fn pop(&mut self) -> Option<UndoTransaction> {
        self.0.pop()
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}
