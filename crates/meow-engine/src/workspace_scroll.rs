//! Per-buffer scroll/viewport state, keyed by `BufferId`, so each editor tab
//! remembers and restores its own `(top_line, left_col)` instead of sharing one
//! global `scroll_top`/`scroll_left`. Without this, scrolling a long tab down
//! past a short tab's line count (then closing the long tab) paints a blank
//! black canvas.
//!
//! `meow-core` only: no `gpui`, `tokio`, `rmpv`, or `nvim` imports.

use crate::workspace::Workspace;

/// Scroll/viewport state for a single buffer.
#[derive(Debug, Clone, Default)]
pub struct BufferScrollState {
    /// Viewport top line (0-based logical).
    pub top_line: usize,
    /// Horizontal scroll in character columns.
    pub left_col: usize,
}

impl Workspace {
    /// Save the active buffer's `scroll_top`/`scroll_left` into `buffer_scroll`
    /// keyed by its `BufferId`; call before any buffer switch.
    pub fn save_active_scroll(&mut self) {
        let Some(id) = self.active_buffer_id() else {
            return;
        };
        let state = self.buffer_scroll.entry(id).or_default();
        state.top_line = self.scroll_top;
        state.left_col = self.scroll_left;
    }

    /// Load the active buffer's remembered scroll state into `scroll_top`/
    /// `scroll_left`, clamped to its bounds; call after any buffer switch so
    /// each tab resumes at its own scroll position instead of a stale offset
    /// past a short file's end (blank-black-canvas tab-close bug).
    pub fn load_active_scroll(&mut self) {
        let Some(id) = self.active_buffer_id() else {
            return;
        };
        let line_count = self.active_buffer().map(|b| b.line_count()).unwrap_or(0);
        if line_count == 0 {
            return;
        }
        let max_top = line_count.saturating_sub(1);
        let current_top = self.buffer_scroll.get(&id).map(|s| s.top_line).unwrap_or(0);
        let current_left = self.buffer_scroll.get(&id).map(|s| s.left_col).unwrap_or(0);
        let top_line = current_top.min(max_top);
        let line_len = self
            .active_buffer()
            .map(|b| b.line_len(top_line).unwrap_or(0))
            .unwrap_or(0);
        let left_col = current_left.min(line_len);
        if let Some(state) = self.buffer_scroll.get_mut(&id) {
            state.top_line = top_line;
            state.left_col = left_col;
        }
        self.scroll_top = top_line;
        self.scroll_left = left_col;
    }

    /// Clamp the active buffer's scroll to its current bounds; call on every
    /// render so a shrank buffer never paints a blank canvas because
    /// `scroll_top` is past its line count.
    pub fn clamp_scroll_for_active_buffer(&mut self) {
        let (top_line, line_len) = {
            let buf = match self.active_buffer() {
                Some(b) => b,
                None => return,
            };
            let line_count = buf.line_count();
            let top_line = self.scroll_top.min(line_count.saturating_sub(1));
            let line_len = buf.line_len(top_line).unwrap_or(0);
            (top_line, line_len)
        };
        let scroll_left = self.scroll_left.min(line_len);
        self.scroll_top = top_line;
        self.scroll_left = scroll_left;
        if let Some(id) = self.active_buffer_id()
            && let Some(state) = self.buffer_scroll.get_mut(&id)
        {
            state.top_line = top_line;
            state.left_col = scroll_left;
        }
    }
}
