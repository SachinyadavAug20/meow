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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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
}

impl SplitState {
    /// Create a fresh, unsplit state.
    pub fn new() -> Self {
        Self {
            enabled: false,
            secondary_buffer_idx: None,
            active_pane: SplitPane::Left,
            secondary_scroll_row: 0,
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
}
