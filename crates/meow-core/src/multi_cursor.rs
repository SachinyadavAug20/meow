//! Multi-cursor state: a set of cursor ranges with a designated primary
//! cursor. Pure data — zero GUI dependencies — so it can be unit tested and
//! shared between the engine (buffer mutations) and the UI (rendering).

use std::cmp::Ordering;

use crate::Position;

/// A single cursor selection spanning `anchor` to `head`.
///
/// The `head` is the active end of the selection (where the cursor paints).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CursorRange {
    /// Selection anchor (fixed end of the selection).
    pub anchor: Position,
    /// Selection head (active end; where the cursor paints).
    pub head: Position,
}

impl CursorRange {
    /// A selection spanning from `anchor` to `head`.
    pub fn new(anchor: Position, head: Position) -> Self {
        Self { anchor, head }
    }

    /// A zero-length selection (just a cursor) at `pos`.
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

    /// The anchor (fixed end) of the selection.
    pub fn anchor(self) -> Position {
        self.anchor
    }

    /// The head (active end) of the selection.
    pub fn head(self) -> Position {
        self.head
    }

    /// Returns the start (minimum) position of the selection in document order.
    pub fn start(self) -> Position {
        if self.head.after_or_equal(self.anchor) {
            self.anchor
        } else {
            self.head
        }
    }

    /// Returns the end (maximum) position of the selection in document order.
    pub fn end(self) -> Position {
        if self.head.after_or_equal(self.anchor) {
            self.head
        } else {
            self.anchor
        }
    }
}

/// A collection of cursor ranges with one designated primary cursor.
///
/// Invariant: `primary` is always a valid index into `ranges` whenever
/// `ranges` is non-empty. The primary cursor is the one that receives typed
/// input and whose position is reported in the status bar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MultiCursor {
    /// All active cursor ranges.
    pub ranges: Vec<CursorRange>,
    /// Index of the primary range within `ranges`.
    pub primary: usize,
}

impl MultiCursor {
    /// A single primary cursor at the origin.
    pub fn single(pos: Position) -> Self {
        Self {
            ranges: vec![CursorRange::caret(pos)],
            primary: 0,
        }
    }

    /// Returns the number of active cursors.
    pub fn len(&self) -> usize {
        self.ranges.len()
    }

    /// Returns `true` when there are no cursors (should not happen normally).
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// Returns `true` when more than one cursor is active.
    pub fn is_multi(&self) -> bool {
        self.ranges.len() > 1
    }

    /// The primary cursor range.
    pub fn primary(&self) -> &CursorRange {
        &self.ranges[self.primary]
    }

    /// The primary cursor range, mutably.
    pub fn primary_mut(&mut self) -> &mut CursorRange {
        &mut self.ranges[self.primary]
    }

    /// The primary cursor's head position.
    pub fn primary_head(&self) -> Position {
        self.ranges[self.primary].head
    }

    /// All ranges sorted by document position (primary first for stable tie
    /// breaking). Used for rendering and for applying edits in document order.
    pub fn sorted_by_position(&self) -> Vec<(usize, CursorRange)> {
        let mut indexed: Vec<(usize, CursorRange)> = self
            .ranges
            .iter()
            .enumerate()
            .map(|(i, r)| (i, *r))
            .collect();
        indexed.sort_by(|a, b| {
            let a_start = a.1.start();
            let b_start = b.1.start();
            let ord = if a_start.after_or_equal(b_start) && b_start.after_or_equal(a_start) {
                // Same line+col: compare ends.
                Ordering::Equal
            } else if a_start.after_or_equal(b_start) {
                Ordering::Greater
            } else {
                Ordering::Less
            };
            ord.then_with(|| {
                let a_end = a.1.end();
                let b_end = b.1.end();
                if a_end.after_or_equal(b_end) && b_end.after_or_equal(a_end) {
                    Ordering::Equal
                } else if a_end.after_or_equal(b_end) {
                    Ordering::Greater
                } else {
                    Ordering::Less
                }
            })
            .then_with(|| a.0.cmp(&b.0))
        });
        // Move the primary range to the front when positions tie so typed
        // input applies to a deterministic range.
        if let Some(pos) = indexed.iter().position(|(i, _)| *i == self.primary) {
            let primary = indexed.remove(pos);
            indexed.insert(0, primary);
        }
        indexed
    }

    /// Replace all ranges with a single primary cursor at `pos`.
    pub fn collapse_to_primary(&mut self, pos: Position) {
        self.ranges = vec![CursorRange::caret(pos)];
        self.primary = 0;
    }

    /// Replace all ranges with a single primary range.
    pub fn collapse_to_range(&mut self, range: CursorRange) {
        self.ranges = vec![range];
        self.primary = 0;
    }

    /// Append `range`, returning `true` if it was added (i.e. it does not
    /// overlap an existing range). Overlapping ranges are deduplicated so
    /// typing never mutates the same characters twice.
    pub fn add_range(&mut self, range: CursorRange) -> bool {
        if self.ranges.iter().any(|r| overlaps(*r, range)) {
            return false;
        }
        self.primary = self.ranges.len();
        self.ranges.push(range);
        true
    }

    /// Remove the range at `index`, clamping `primary` to a valid index.
    pub fn remove_at(&mut self, index: usize) {
        if index >= self.ranges.len() {
            return;
        }
        self.ranges.remove(index);
        if self.ranges.is_empty() {
            // Always keep at least one cursor.
            self.ranges.push(CursorRange::caret(Position::origin()));
            self.primary = 0;
            return;
        }
        self.primary = self.primary.min(self.ranges.len() - 1);
    }

    /// Remove the primary range, falling back to the next range (or the
    /// previous one if the primary was last).
    pub fn remove_primary(&mut self) {
        let target = self.primary;
        self.remove_at(target);
        // After removal, `primary` was clamped; move it back toward the
        // removed slot so the next primary is stable.
        if self.primary >= self.ranges.len() {
            self.primary = self.ranges.len() - 1;
        }
    }
}

/// Returns `true` if two ranges share any character positions.
fn overlaps(a: CursorRange, b: CursorRange) -> bool {
    let a_start = a.start();
    let a_end = a.end();
    let b_start = b.start();
    let b_end = b.end();
    // Ranges overlap when each one starts before the other ends.
    let a_before_b = !a_end.after_or_equal(b_start);
    let b_before_a = !b_end.after_or_equal(a_start);
    !(a_before_b || b_before_a)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(line: usize, col: usize) -> Position {
        Position { line, col }
    }

    #[test]
    fn single_cursor_starts_with_one_range() {
        let mc = MultiCursor::single(pos(0, 5));
        assert_eq!(mc.len(), 1);
        assert!(!mc.is_multi());
        assert_eq!(mc.primary_head(), pos(0, 5));
    }

    #[test]
    fn add_non_overlapping_range_becomes_primary() {
        let mut mc = MultiCursor::single(pos(0, 0));
        let added = mc.add_range(CursorRange::caret(pos(2, 3)));
        assert!(added);
        assert_eq!(mc.len(), 2);
        assert_eq!(mc.primary, 1);
        assert_eq!(mc.primary_head(), pos(2, 3));
    }

    #[test]
    fn add_overlapping_range_is_rejected() {
        let mut mc = MultiCursor::single(pos(0, 0));
        mc.ranges.push(CursorRange::new(pos(0, 0), pos(0, 4)));
        let added = mc.add_range(CursorRange::new(pos(0, 2), pos(0, 6)));
        assert!(!added);
        assert_eq!(mc.len(), 2);
    }

    #[test]
    fn collapse_to_primary_keeps_one_cursor() {
        let mut mc = MultiCursor::single(pos(0, 0));
        mc.add_range(CursorRange::caret(pos(5, 5)));
        mc.collapse_to_primary(pos(9, 9));
        assert_eq!(mc.len(), 1);
        assert!(!mc.is_multi());
        assert_eq!(mc.primary_head(), pos(9, 9));
    }

    #[test]
    fn sorted_by_position_orders_ranges() {
        let mut mc = MultiCursor::single(pos(5, 5));
        mc.add_range(CursorRange::caret(pos(1, 1)));
        let sorted = mc.sorted_by_position();
        assert_eq!(sorted[0].0, 1); // range at line 1 comes first
        assert_eq!(sorted[0].1.head(), pos(1, 1));
    }
}
