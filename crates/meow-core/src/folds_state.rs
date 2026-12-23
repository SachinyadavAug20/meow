//! Fold state tracking: which fold ranges are currently collapsed.
//!
//! Pure state with no I/O or dependencies beyond `meow-core`.

use std::collections::HashSet;

use crate::folds::FoldRange;

/// Fold state: set of collapsed fold start lines.
#[derive(Debug, Clone, Default)]
pub struct FoldState {
    /// Lines whose fold range is currently collapsed.
    pub collapsed: HashSet<usize>,
}

impl FoldState {
    /// Toggle the fold at `line`. Returns `true` if state changed.
    pub fn toggle_at(&mut self, line: usize, ranges: &[FoldRange]) -> bool {
        let range = ranges.iter().find(|r| r.start_line == line);
        match range {
            Some(r) => {
                if self.collapsed.contains(&r.start_line) {
                    self.collapsed.remove(&r.start_line);
                } else {
                    self.collapsed.insert(r.start_line);
                }
                true
            }
            None => false,
        }
    }

    /// Collapse the fold at `line`. Returns `true` if state changed.
    pub fn collapse_at(&mut self, line: usize, ranges: &[FoldRange]) -> bool {
        let range = ranges.iter().find(|r| r.start_line == line);
        match range {
            Some(r) => {
                let was = self.collapsed.contains(&r.start_line);
                self.collapsed.insert(r.start_line);
                !was
            }
            None => false,
        }
    }

    /// Expand the fold at `line`. Returns `true` if state changed.
    pub fn expand_at(&mut self, line: usize, ranges: &[FoldRange]) -> bool {
        let range = ranges.iter().find(|r| r.start_line == line);
        match range {
            Some(r) => {
                let was = self.collapsed.contains(&r.start_line);
                self.collapsed.remove(&r.start_line);
                was
            }
            None => false,
        }
    }

    /// Collapse all folds.
    pub fn collapse_all(&mut self, ranges: &[FoldRange]) {
        for r in ranges {
            self.collapsed.insert(r.start_line);
        }
    }

    /// Expand all folds.
    pub fn expand_all(&mut self) {
        self.collapsed.clear();
    }

    /// Returns `true` if `line` is hidden inside a collapsed fold range.
    pub fn is_hidden(&self, line: usize, ranges: &[FoldRange]) -> bool {
        ranges.iter().any(|r| {
            self.collapsed.contains(&r.start_line) && line > r.start_line && line < r.end_line
        })
    }

    /// Returns the number of hidden lines after `start_line` within its fold
    /// range, if the fold at `start_line` is collapsed.
    pub fn hidden_count_after(&self, start_line: usize, ranges: &[FoldRange]) -> Option<usize> {
        if self.collapsed.contains(&start_line) {
            let range = ranges.iter().find(|r| r.start_line == start_line)?;
            Some(range.end_line.saturating_sub(start_line + 1))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_state_toggle() {
        let ranges = vec![FoldRange {
            start_line: 0,
            end_line: 3,
        }];
        let mut state = FoldState::default();
        assert!(!state.is_hidden(1, &ranges));
        assert!(state.toggle_at(0, &ranges));
        assert!(state.is_hidden(1, &ranges));
        assert!(state.is_hidden(2, &ranges));
        assert!(!state.is_hidden(0, &ranges));
        assert!(!state.is_hidden(3, &ranges));
        assert!(state.toggle_at(0, &ranges));
        assert!(!state.is_hidden(1, &ranges));
    }

    #[test]
    fn fold_state_collapse_all_expand_all() {
        let ranges = vec![
            FoldRange {
                start_line: 0,
                end_line: 3,
            },
            FoldRange {
                start_line: 5,
                end_line: 7,
            },
        ];
        let mut state = FoldState::default();
        state.collapse_all(&ranges);
        assert!(state.is_hidden(1, &ranges));
        assert!(state.is_hidden(6, &ranges));
        state.expand_all();
        assert!(!state.is_hidden(1, &ranges));
        assert!(!state.is_hidden(6, &ranges));
    }

    #[test]
    fn fold_hidden_count_after() {
        let ranges = vec![FoldRange {
            start_line: 0,
            end_line: 5,
        }];
        let mut state = FoldState::default();
        assert_eq!(state.hidden_count_after(0, &ranges), None);
        state.collapse_at(0, &ranges);
        assert_eq!(state.hidden_count_after(0, &ranges), Some(4));
    }
}
