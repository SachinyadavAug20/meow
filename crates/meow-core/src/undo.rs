use crate::Position;

/// A single undoable edit record.
#[derive(Debug, Clone)]
pub struct EditRecord {
    /// The byte range in the document that was replaced.
    pub char_start: usize,
    pub char_end: usize,
    /// The text that was inserted (if any).
    pub inserted: String,
    /// The text that was removed (if any).
    pub removed: String,
    /// The cursor position after the edit.
    pub cursor: Position,
}

#[derive(Debug, Clone, Default)]
pub struct UndoStack(Vec<EditRecord>);

impl UndoStack {
    pub(crate) fn push(&mut self, record: EditRecord) {
        self.0.push(record);
    }

    pub(crate) fn pop(&mut self) -> Option<EditRecord> {
        self.0.pop()
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}
