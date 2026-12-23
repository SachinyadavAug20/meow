//! Comment-toggle wiring for `Ctrl+/`, `gcc`, and `gc`.
//!
//! Applies [`crate::meow_core::comments::toggle_lines_comment`] as a single
//! undoable transaction on the active buffer. Zero decorative animation.

use crate::view::EditorView;
use gpui::Context;
use meow_core::Position;

/// Toggle line comments on the current line (Normal / Insert) or the selected
/// lines (Visual / VisualLine). Language-aware via
/// [`meow_core::comments::toggle_lines_comment`].
pub(crate) fn toggle_line_comment(view: &mut EditorView, cx: &mut Context<EditorView>) {
    let Some(buf) = view.session.workspace.active_buffer_mut() else {
        return;
    };
    let anchor = view.session.selection.anchor.line;
    let head = view.session.selection.head.line;
    let (start, end) = if anchor <= head {
        (anchor, head)
    } else {
        (head, anchor)
    };
    let line_count = buf.line_count();
    if start >= line_count {
        return;
    }
    let end = end.min(line_count - 1);
    // Gather current lines (immutable borrows end before we mutate below).
    let lines: Vec<String> = (start..=end).filter_map(|l| buf.line_str(l)).collect();
    let changes = meow_core::comments::toggle_lines_comment(
        &lines,
        0,
        lines.len().saturating_sub(1),
        buf.language,
    );
    if changes.is_empty() {
        return;
    }
    buf.begin_transaction();
    for (rel_idx, new_line) in &changes {
        let line = start + rel_idx;
        let start_char = buf.pos_to_char(Position { line, col: 0 });
        let line_len = buf.line_len(line).unwrap_or(0);
        let end_char = buf.pos_to_char_inclusive(Position {
            line,
            col: line_len,
        });
        buf.delete_range(start_char, end_char);
        buf.insert_str(Position { line, col: 0 }, new_line);
    }
    buf.commit_transaction();
    cx.notify();
}
