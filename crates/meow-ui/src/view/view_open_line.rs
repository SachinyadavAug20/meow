//! Smart auto-indent wiring for `o` / `O` in Normal mode.
//!
//! Called from `EditorView::handle_key_down` after the Vim engine opens a new
//! line. Pure UI layer — the nvim-oracle engine is untouched.

use crate::view::EditorView;
use meow_core::{KeyInput, Mode, Position};
use meow_engine::vim::PendingKey;

impl EditorView {
    /// Detect `o` / `O` pressed in Normal mode *before* the engine runs, and
    /// capture the relevant line text so smart indentation can be applied
    /// after the new line is opened.
    ///
    /// Returns `(is_below, target_line, prev_line_text)` where:
    /// - `is_below` is true for `o` (open below), false for `O` (open above).
    /// - `target_line` is the line index of the newly opened line.
    /// - `prev_line_text` is the text of the line to derive indent from.
    pub(crate) fn capture_open_line_context(
        &self,
        core_key: &KeyInput,
    ) -> (bool, Option<usize>, Option<String>) {
        // Only capture o/O when no operator/pending key is in flight, so
        // things like `d o` (delete then open) or `g o` don't trigger smart
        // indent on the wrong line or corrupt the buffer.
        if self.session.vim.pending != PendingKey::None {
            return (false, None, None);
        }
        if self.session.vim.mode != Mode::Normal {
            return (false, None, None);
        }
        let buf = self.session.workspace.active_buffer();
        let pos = buf.map(|b| b.cursor_position());
        match core_key {
            KeyInput::Char('o') => {
                let target = pos.map(|p| p.line + 1);
                let text =
                    pos.and_then(|p| buf.and_then(|b| b.line_str(p.line).map(|s| s.to_string())));
                (true, target, text)
            }
            KeyInput::Char('O') => {
                let target = pos.map(|p| p.line);
                let text =
                    pos.and_then(|p| buf.and_then(|b| b.line_str(p.line).map(|s| s.to_string())));
                (false, target, text)
            }
            _ => (false, None, None),
        }
    }

    /// Apply smart indentation after `o` / `O` opened a new line.
    ///
    /// `is_below` selects `compute_open_below_indent` vs
    /// `compute_open_above_indent`. Inserts the computed indent at
    /// `(target_line, 0)` and moves the cursor to the end of the indent.
    pub(crate) fn apply_open_line_indent(
        &mut self,
        is_below: bool,
        target_line: usize,
        line_text: &str,
    ) {
        let indent = if is_below {
            crate::view::view_smart_indent::compute_open_below_indent(line_text, self.indent_style)
        } else {
            crate::view::view_smart_indent::compute_open_above_indent(line_text)
        };
        if indent.is_empty() {
            return;
        }
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return;
        };
        buf.insert_str(
            Position {
                line: target_line,
                col: 0,
            },
            &indent,
        );
        buf.set_cursor_position(Position {
            line: target_line,
            col: indent.chars().count(),
        });
    }
}
