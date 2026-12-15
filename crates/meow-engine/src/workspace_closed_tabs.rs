//! Closed-tab history for `Ctrl+Shift+T` reopen.
//! Kept separate from `workspace.rs` to stay under the 300 LOC cap.

use crate::workspace::Workspace;
use meow_core::Position;

impl Workspace {
    /// Reopen the most recently closed file tab, restoring its cursor
    /// position. Returns `true` if a tab was reopened.
    pub fn reopen_closed_tab(&mut self) -> bool {
        let Some((path, line, col)) = self.closed_tabs.pop() else {
            return false;
        };
        self.open_file(&path);
        if let Some(buf) = self.active_buffer_mut() {
            let last_line = buf.line_count().saturating_sub(1);
            let target_line = line.min(last_line);
            let last_col = buf.line_len(target_line).unwrap_or(0);
            let target_col = col.min(last_col.saturating_sub(1));
            buf.set_cursor_position(Position {
                line: target_line,
                col: target_col,
            });
        }
        self.home_screen = false;
        true
    }
}
