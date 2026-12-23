//! Cross-file jump list (`Ctrl-o` back / `Ctrl-i` forward).
//!
//! Pure `meow-engine` logic: records `(path, position)` jump locations so the
//! UI can navigate backward and forward across files. Zero `gpui`.

use meow_core::Position;
use std::path::PathBuf;

/// A recorded jump location: a file plus a cursor position within it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JumpLocation {
    pub path: PathBuf,
    pub pos: Position,
}

/// Bounded jump list. New jumps append and truncate any forward history.
#[derive(Debug, Clone, Default)]
pub struct JumpList {
    jumps: Vec<JumpLocation>,
    /// Index of the "current" location: `jumps[cursor]` is where we are.
    cursor: usize,
}

const MAX_JUMPS: usize = 64;

impl JumpList {
    /// Record a jump location. Consecutive identical `(path, line)` entries are
    /// deduplicated, forward history after the cursor is truncated, and the
    /// list is capped at [`MAX_JUMPS`].
    pub fn push(&mut self, loc: JumpLocation) {
        if self.jumps.last() == Some(&loc) {
            return;
        }
        // Drop any forward history ahead of the cursor, then append.
        self.jumps.truncate(self.cursor + 1);
        self.jumps.push(loc);
        self.cursor = self.jumps.len().saturating_sub(1);
        if self.jumps.len() > MAX_JUMPS {
            let drop = self.jumps.len() - MAX_JUMPS;
            self.jumps.drain(..drop);
            self.cursor = MAX_JUMPS.saturating_sub(1);
        }
    }

    /// Jump back to the previous location, returning where to navigate.
    /// `current` is the location we are departing from (recorded as the latest
    /// entry unless it duplicates the last). Returns `None` at the start of
    /// history.
    pub fn jump_back(&mut self, current: JumpLocation) -> Option<JumpLocation> {
        if self.jumps.last() != Some(&current) {
            self.jumps.truncate(self.cursor);
            self.jumps.push(current);
            self.cursor = self.jumps.len().saturating_sub(1);
        }
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        self.jumps.get(self.cursor).cloned()
    }

    /// Jump forward to the next location, returning where to navigate.
    /// Returns `None` at the end of history.
    pub fn jump_forward(&mut self) -> Option<JumpLocation> {
        if self.cursor + 1 >= self.jumps.len() {
            return None;
        }
        self.cursor += 1;
        self.jumps.get(self.cursor).cloned()
    }

    pub fn len(&self) -> usize {
        self.jumps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.jumps.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loc(path: &str, line: usize) -> JumpLocation {
        JumpLocation {
            path: PathBuf::from(path),
            pos: Position { line, col: 0 },
        }
    }

    #[test]
    fn push_records_and_back_forward_navigate() {
        let mut jl = JumpList::default();
        // Start at A.
        jl.push(loc("a.rs", 1));
        assert_eq!(jl.jump_back(loc("a.rs", 1)), None); // start of history

        // Jump A -> B (push departure A? No: push arrival B as current).
        // Model: push makes loc current.
        jl.push(loc("b.rs", 5));
        assert_eq!(jl.jump_back(loc("b.rs", 5)), Some(loc("a.rs", 1)));
        // Now at a.rs:1. Forward returns to b.rs:5.
        assert_eq!(jl.jump_forward(), Some(loc("b.rs", 5)));
        // Forward again at end → None.
        assert_eq!(jl.jump_forward(), None);
    }

    #[test]
    fn push_deduplicates_consecutive_identical() {
        let mut jl = JumpList::default();
        jl.push(loc("a.rs", 1));
        jl.push(loc("a.rs", 1)); // duplicate, ignored
        assert_eq!(jl.len(), 1);
        // Different line on same file is a new entry.
        jl.push(loc("a.rs", 2));
        assert_eq!(jl.len(), 2);
    }

    #[test]
    fn push_truncates_forward_history() {
        let mut jl = JumpList::default();
        jl.push(loc("a.rs", 1));
        jl.push(loc("b.rs", 2));
        // Go back to a.rs:1 (cursor now 0; b.rs:2 is forward history).
        assert_eq!(jl.jump_back(loc("b.rs", 2)), Some(loc("a.rs", 1)));
        // Forward returns to b.rs:2 (cursor now 1).
        assert_eq!(jl.jump_forward(), Some(loc("b.rs", 2)));
        // A new jump from b.rs:2 appends (no forward history ahead).
        jl.push(loc("c.rs", 3));
        assert_eq!(jl.jump_forward(), None);
        // Walking back: c.rs:3 -> b.rs:2 -> a.rs:1.
        assert_eq!(jl.jump_back(loc("c.rs", 3)), Some(loc("b.rs", 2)));
        assert_eq!(jl.jump_back(loc("b.rs", 2)), Some(loc("a.rs", 1)));
    }

    #[test]
    fn push_caps_at_sixty_four() {
        let mut jl = JumpList::default();
        for i in 0..70 {
            jl.push(JumpLocation {
                path: PathBuf::from(format!("f{i}.rs")),
                pos: Position { line: i, col: 0 },
            });
        }
        assert_eq!(jl.len(), MAX_JUMPS);
        // Oldest entries dropped.
        assert!(!jl.jumps.iter().any(|l| l.path.as_os_str() == "f0.rs"));
    }

    #[test]
    fn jump_back_start_of_history_returns_none() {
        let mut jl = JumpList::default();
        jl.push(loc("only.rs", 1));
        assert_eq!(jl.jump_back(loc("only.rs", 1)), None);
    }
}
