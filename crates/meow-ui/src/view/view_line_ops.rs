//! Tab lifecycle and line-manipulation UI actions.
//!
//! Pure UI layer: applies `meow_core::line_ops` transformations to the active
//! buffer as a single undoable transaction, then updates cursor/selection.

use crate::view::EditorView;
use gpui::Context;
use meow_core::{Position, line_ops};

impl EditorView {
    /// Move the current line (or selected range) up by one line (Alt+Up).
    /// Returns `true` if a move was performed.
    pub(crate) fn move_selection_up(&mut self, cx: &mut Context<Self>) -> bool {
        self.apply_line_op(cx, |lines, start, end| {
            line_ops::move_lines_up(lines, start, end)
        })
    }

    /// Move the current line (or selected range) down by one line (Alt+Down).
    /// Returns `true` if a move was performed.
    pub(crate) fn move_selection_down(&mut self, cx: &mut Context<Self>) -> bool {
        self.apply_line_op(cx, |lines, start, end| {
            line_ops::move_lines_down(lines, start, end)
        })
    }

    /// Duplicate the current line (or selected range) down (Shift+Alt+Down).
    /// Returns `true` if a duplication was performed.
    pub(crate) fn duplicate_selection_down(&mut self, cx: &mut Context<Self>) -> bool {
        self.apply_line_op(cx, |lines, start, end| {
            let (out, new_start, new_end) = line_ops::duplicate_lines(lines, start, end);
            Some((out, new_start, new_end))
        })
    }

    /// Sort the current line range lexicographically (`:sort`).
    /// Returns `true` if a sort was performed.
    pub(crate) fn sort_selection_lines(&mut self, cx: &mut Context<Self>) -> bool {
        self.apply_line_op(cx, |lines, start, end| {
            let out = line_ops::sort_lines(lines, start, end);
            Some((out, start, end))
        })
    }

    /// Sort the current line range in reverse lexicographic order.
    /// Returns `true` if a sort was performed.
    pub(crate) fn sort_selection_lines_descending(&mut self, cx: &mut Context<Self>) -> bool {
        self.apply_line_op(cx, |lines, start, end| {
            let out = line_ops::sort_lines_descending(lines, start, end);
            Some((out, start, end))
        })
    }

    /// Trim trailing whitespace from the current line range.
    /// Returns `true` if any whitespace was trimmed.
    pub(crate) fn trim_trailing_whitespace_selection(&mut self, cx: &mut Context<Self>) -> bool {
        self.apply_line_op(cx, |lines, start, end| {
            let out = line_ops::trim_trailing_whitespace_lines(lines, start, end);
            Some((out, start, end))
        })
    }

    /// Apply a `meow_core::line_ops` transformation to the active buffer's
    /// line range as a single undoable edit.
    ///
    /// `op` receives `(lines, start, end)` and returns
    /// `Option<(updated_lines, new_start, new_end)>`.
    fn apply_line_op<F>(&mut self, cx: &mut Context<Self>, op: F) -> bool
    where
        F: FnOnce(&[String], usize, usize) -> Option<(Vec<String>, usize, usize)>,
    {
        let Some(buf) = self.session.workspace.active_buffer() else {
            return false;
        };
        let line_count = buf.line_count();
        if line_count == 0 {
            return false;
        }
        // Determine the affected range: current selection head-to-anchor if a
        // selection is active, otherwise the current line only.
        let (start, end) = if self.session.selection.anchor != self.session.selection.head {
            let a = self.session.selection.anchor.line;
            let h = self.session.selection.head.line;
            (a.min(h), a.max(h))
        } else {
            let line = buf.cursor_position().line;
            (line, line)
        };
        let end = end.min(line_count.saturating_sub(1));
        // Gather lines.
        let lines: Vec<String> = (start..=end).filter_map(|l| buf.line_str(l)).collect();
        if lines.is_empty() {
            return false;
        }
        let Some((updated, new_start, _new_end)) = op(&lines, start, end) else {
            return false;
        };
        // Apply as a single undoable transaction: delete the old range, insert
        // the new text at the same position.
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return false;
        };
        buf.begin_transaction();
        let start_char = buf.pos_to_char(Position {
            line: start,
            col: 0,
        });
        let end_line_len = buf.line_len(end).unwrap_or(0);
        let end_char = buf.pos_to_char_inclusive(Position {
            line: end,
            col: end_line_len,
        });
        if end_char > start_char {
            buf.delete_range(start_char, end_char);
        }
        let new_text = updated.join("\n");
        if !new_text.is_empty() {
            buf.insert_str(
                Position {
                    line: start,
                    col: 0,
                },
                &new_text,
            );
        }
        buf.commit_transaction();
        // Move cursor to the start of the new block.
        buf.set_cursor_position(Position {
            line: new_start,
            col: 0,
        });
        cx.notify();
        true
    }
}
