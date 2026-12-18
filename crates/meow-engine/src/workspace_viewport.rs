//! Viewport state management for `Workspace`.
//!
//! Tracks `viewport_top`, `viewport_rows`, and `viewport_scroll_dirty` used by
//! the viewport scroll engine (Phase 3).

use crate::workspace::Workspace;

impl Workspace {
    /// Set the scrolloff margin (`:set so=N`).
    pub fn set_scrolloff(&mut self, value: usize) {
        self.scrolloff = value;
    }

    /// Show/hide absolute line numbers (`:set nu` / `:set nonu`).
    pub fn set_number(&mut self, enabled: bool) {
        self.number = enabled;
    }

    /// Toggle relative line numbers (`:set invrnu`).
    pub fn toggle_relative_numbers(&mut self) {
        self.show_relative_numbers = !self.show_relative_numbers;
    }

    /// Enable/disable relative line numbers (`:set rnu` / `:set nornu`).
    pub fn set_relative_numbers(&mut self, enabled: bool) {
        self.show_relative_numbers = enabled;
    }

    /// Take and reset the `viewport_scroll_dirty` flag. Returns true if an
    /// explicit ViewportScroll command updated viewport_top since the last
    /// frame.
    pub fn take_viewport_scroll_dirty(&mut self) -> bool {
        let dirty = self.viewport_scroll_dirty;
        self.viewport_scroll_dirty = false;
        dirty
    }
}
