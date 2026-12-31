//! Per-buffer fold state storage for the editor view.
//!
//! Maps buffer id/path to a `meow_core::folds::FoldState`. Fold ranges are
//! recomputed when the active buffer changes or after edits.

use std::collections::HashMap;

use crate::view::EditorView;
use meow_core::folds::FoldRange;
use meow_core::folds_state::FoldState;

/// Per-buffer fold state, keyed by buffer path (fallback to buffer id).
#[derive(Debug, Clone, Default)]
pub struct FoldViewState {
    /// Buffer id -> fold state.
    pub states: HashMap<usize, FoldState>,
    /// Buffer id -> cached fold ranges (recomputed on edit / buffer switch).
    pub ranges: HashMap<usize, Vec<FoldRange>>,
}

impl FoldViewState {
    pub fn new() -> Self {
        Self {
            states: HashMap::new(),
            ranges: HashMap::new(),
        }
    }

    /// Get (or create) the fold state for `buffer_id`.
    pub fn state_for(&mut self, buffer_id: usize) -> &mut FoldState {
        self.states.entry(buffer_id).or_default()
    }

    /// Get the cached fold ranges for `buffer_id`.
    pub fn ranges_for(&self, buffer_id: usize) -> Option<&Vec<FoldRange>> {
        self.ranges.get(&buffer_id)
    }

    /// Set cached fold ranges for `buffer_id`.
    pub fn set_ranges(&mut self, buffer_id: usize, ranges: Vec<FoldRange>) {
        self.ranges.insert(buffer_id, ranges);
    }

    /// Clear all cached state (e.g. on workspace reset).
    pub fn clear(&mut self) {
        self.states.clear();
        self.ranges.clear();
    }
}

/// EditorView fold query helpers.
impl EditorView {
    /// Returns the fold ranges for the active buffer, computing them on first
    /// access. Returns `None` when there is no active buffer.
    pub fn active_fold_ranges(&mut self) -> Option<Vec<FoldRange>> {
        let buf = self.session.workspace.active_buffer()?;
        let buffer_id = buf.id.0 as usize;
        if let Some(r) = self.folds.ranges_for(buffer_id) {
            return Some(r.clone());
        }
        let lines: Vec<String> = (0..buf.line_count())
            .filter_map(|i| buf.line_str(i))
            .collect();
        let line_refs: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
        let computed = meow_core::folds::compute_fold_ranges(&line_refs);
        self.folds.set_ranges(buffer_id, computed.clone());
        Some(computed)
    }

    /// Returns `true` if `line` is hidden inside a collapsed fold of the
    /// active buffer.
    pub fn is_line_fold_hidden(&mut self, line: usize) -> bool {
        let Some(buf) = self.session.workspace.active_buffer() else {
            return false;
        };
        let buffer_id = buf.id.0 as usize;
        let ranges = match self.folds.ranges_for(buffer_id) {
            Some(r) => r.clone(),
            None => return false,
        };
        let state = self.folds.state_for(buffer_id);
        state.is_hidden(line, &ranges)
    }

    /// Returns the number of hidden lines after `header_line` if that line is
    /// a collapsed fold header of the active buffer, `None` otherwise.
    pub fn fold_hidden_count_after(&mut self, header_line: usize) -> Option<usize> {
        let buf = self.session.workspace.active_buffer()?;
        let buffer_id = buf.id.0 as usize;
        let ranges = self.folds.ranges_for(buffer_id)?.clone();
        let state = self.folds.state_for(buffer_id);
        state.hidden_count_after(header_line, &ranges)
    }

    /// Recompute fold ranges for the active buffer (call after buffer edits).
    pub fn recompute_folds_for_active_buffer(&mut self) {
        let Some(buf) = self.session.workspace.active_buffer() else {
            return;
        };
        let buffer_id = buf.id.0 as usize;
        let lines: Vec<String> = (0..buf.line_count())
            .filter_map(|i| buf.line_str(i))
            .collect();
        let line_refs: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
        let computed = meow_core::folds::compute_fold_ranges(&line_refs);
        self.folds.set_ranges(buffer_id, computed);
    }
}
