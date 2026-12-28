//! Vertical split-pane state stored on [`EditorView`].
//!
//! Splitting the editor canvas reuses the single [`EditorSession`]: the
//! secondary pane scrolls a *different buffer index* beside the primary
//! canvas. Clicking the secondary pane swaps it into the active buffer, so
//! all Vim motions, LSP, and editing keep working without duplicating the
//! session. Pure Rust, zero `gpui`.

/// Which pane currently owns the cursor / editing focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitPane {
    #[default]
    Left,
    Right,
}

/// Lightweight vertical split state.
///
/// `secondary_buffer_idx` indexes into `EditorSession.workspace.buffers`.
/// It defaults to the previously active buffer, or the same buffer when only
/// one tab is open.
///
/// `split_ratio` is the fraction of the editor width given to the primary
/// (left) pane, clamped to `[0.25, 0.75]`. Dragging the resizer sash updates
/// it and it is persisted with session state.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SplitState {
    /// Whether the vertical split is currently shown.
    pub enabled: bool,
    /// Buffer index shown in the secondary (right) pane, if any.
    pub secondary_buffer_idx: Option<usize>,
    /// Which pane is focused (receives Vim motions and edits).
    pub active_pane: SplitPane,
    /// Scroll row for the secondary pane (kept separate from the primary
    /// workspace scroll so each pane scrolls independently).
    pub secondary_scroll_row: usize,
    /// Fraction of editor width allocated to the primary (left) pane, in
    /// `[0.0, 1.0]`. Default `0.5` (50/50). Dragged by the resizer sash.
    pub split_ratio: f32,
}

impl SplitState {
    /// Create a fresh, unsplit state.
    pub fn new() -> Self {
        Self {
            enabled: false,
            secondary_buffer_idx: None,
            active_pane: SplitPane::Left,
            secondary_scroll_row: 0,
            split_ratio: 0.5,
        }
    }

    /// Toggle the vertical split on/off.
    ///
    /// When turning on with only one buffer open, the secondary pane shows
    /// the same buffer. Otherwise it shows the previously active buffer.
    pub fn toggle(&mut self, current_idx: usize, buffer_count: usize) {
        if !self.enabled {
            // Turning on: pick a secondary buffer distinct from current when possible.
            self.secondary_buffer_idx = if buffer_count > 1 {
                let mut idx = current_idx;
                while idx == current_idx || idx >= buffer_count {
                    idx = (idx + 1) % buffer_count;
                }
                Some(idx)
            } else {
                Some(current_idx)
            };
            self.enabled = true;
            self.active_pane = SplitPane::Left;
        } else {
            self.enabled = false;
            self.active_pane = SplitPane::Left;
        }
    }

    /// Focus the left (primary) pane.
    pub fn focus_left(&mut self) {
        self.active_pane = SplitPane::Left;
    }

    /// Focus the right (secondary) pane.
    pub fn focus_right(&mut self) {
        self.active_pane = SplitPane::Right;
    }

    /// Clamp `secondary_buffer_idx` into range after buffer closes.
    pub fn clamp_index(&mut self, buffer_count: usize) {
        if let Some(idx) = self.secondary_buffer_idx.as_mut()
            && *idx >= buffer_count
        {
            *idx = buffer_count.saturating_sub(1);
        }
        if buffer_count == 0 {
            self.secondary_buffer_idx = None;
        }
    }

    /// Set the primary-pane split ratio, clamped to `[0.25, 0.75]` so neither
    /// pane collapses to an unusable sliver. (`f32` does not implement `Ord`,
    /// so we clamp with `max`/`min` instead of `clamp`.)
    #[allow(clippy::manual_clamp)]
    pub fn set_split_ratio(&mut self, ratio: f32) {
        self.split_ratio = ratio.max(0.25).min(0.75);
    }

    /// Return the primary (left) pane width fraction.
    #[allow(clippy::manual_clamp)]
    pub fn primary_ratio(self) -> f32 {
        self.split_ratio.max(0.25).min(0.75)
    }

    /// Return the secondary (right) pane width fraction.
    pub fn secondary_ratio(self) -> f32 {
        1.0 - self.primary_ratio()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_ratio_is_clamped_to_usable_range() {
        let mut s = SplitState::new();
        assert_eq!(s.primary_ratio(), 0.5);
        assert_eq!(s.secondary_ratio(), 0.5);

        s.set_split_ratio(0.1);
        assert_eq!(s.primary_ratio(), 0.25);
        assert_eq!(s.secondary_ratio(), 0.75);

        s.set_split_ratio(0.9);
        assert_eq!(s.primary_ratio(), 0.75);
        assert_eq!(s.secondary_ratio(), 0.25);

        s.set_split_ratio(0.5);
        assert_eq!(s.primary_ratio(), 0.5);
    }

    #[test]
    fn toggle_sets_primary_and_secondary_buffers() {
        let mut s = SplitState::new();
        s.toggle(0, 3);
        assert!(s.enabled);
        assert_eq!(s.secondary_buffer_idx, Some(1));
    }
}
