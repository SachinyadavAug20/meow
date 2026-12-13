use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

/// A unique identifier for a `Buffer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BufferId(pub u64);

impl fmt::Display for BufferId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl BufferId {
    pub fn next() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        Self(COUNTER.fetch_add(1, Ordering::Relaxed))
    }
}

/// A cursor position in a buffer: (line, char column), both 0-indexed.
///
/// `col` is a character column (not byte offset). Use `Buffer::pos_to_char`
/// and `Buffer::char_to_pos` to convert between `Position` and rope char index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Position {
    pub line: usize,
    pub col: usize,
}

impl Position {
    pub fn new(line: usize, col: usize) -> Self {
        Self { line, col }
    }

    pub fn origin() -> Self {
        Self { line: 0, col: 0 }
    }

    /// Returns true if this position is at or after `other` in document order.
    pub fn after_or_equal(self, other: Position) -> bool {
        if self.line != other.line {
            return self.line > other.line;
        }
        self.col >= other.col
    }
}

impl Default for Position {
    fn default() -> Self {
        Self::origin()
    }
}

/// A text selection spanning from `anchor` to `head`.
///
/// The `head` is the active end of the selection (where the cursor is).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Selection {
    pub anchor: Position,
    pub head: Position,
}

impl Selection {
    pub fn new(anchor: Position, head: Position) -> Self {
        Self { anchor, head }
    }

    /// Returns a zero-length selection (just a cursor).
    pub fn caret(pos: Position) -> Self {
        Self {
            anchor: pos,
            head: pos,
        }
    }

    /// Returns `true` if the selection is empty (anchor == head).
    pub fn is_empty(self) -> bool {
        self.anchor == self.head
    }

    /// Returns the start (min) position of the selection.
    pub fn start(self) -> Position {
        if self.anchor.after_or_equal(self.head) {
            self.head
        } else {
            self.anchor
        }
    }

    /// Returns the end (max) position of the selection.
    pub fn end(self) -> Position {
        if self.anchor.after_or_equal(self.head) {
            self.anchor
        } else {
            self.head
        }
    }

    /// Returns `true` if the selection spans multiple lines.
    pub fn is_multiline(self) -> bool {
        self.start().line != self.end().line
    }
}

impl Default for Selection {
    fn default() -> Self {
        Self::caret(Position::origin())
    }
}
