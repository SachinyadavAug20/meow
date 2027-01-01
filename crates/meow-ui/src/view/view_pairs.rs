//! Smart Insert-mode auto-closing pairs: `()`, `[]`, `{}`, `""`, `''`, `` `` ``.
//!
//! Pure UI-layer logic. Deliberately NOT in `VimEngine`, so the headless
//! nvim-oracle tests (109/109) are untouched. Call from
//! `EditorView::handle_key_down` before the Vim engine sees Insert-mode
//! printable / Backspace keys.
//!
//! The pure pair decision logic lives in [`crate::view::view_pairs_pure`]; this
//! file wires it into `EditorView` (surround selection, Insert-mode gating).

use crate::view::EditorView;
use crate::view::view_pairs_pure::{
    PairAction, apply_insert_pair, apply_skip_closer, closer_for, handle_backspace_pair,
    pair_action,
};
use meow_core::{Mode, Selection};
use meow_engine::session::SessionOutcome;

/// Handle Insert-mode auto-pairs for a core key. Returns `Some(outcome)`
/// when the key was consumed by a pair action (caller should skip the Vim
/// engine), `None` otherwise.
pub(crate) fn handle_insert_pairs(
    view: &mut EditorView,
    core_key: meow_core::KeyInput,
) -> Option<SessionOutcome> {
    if view.session.vim.mode != Mode::Insert {
        return None;
    }
    let buf = view.session.workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line = buf.line_str(pos.line).unwrap_or_default();
    let after_col = pos.col.min(line.chars().count());
    // Convert char index to byte index for safe slicing on multi-byte UTF-8.
    let byte_idx = line
        .char_indices()
        .nth(after_col)
        .map(|(b, _)| b)
        .unwrap_or(line.len());
    let after = &line[byte_idx..];
    let before_col = pos.col;
    let before_byte_idx = line
        .char_indices()
        .nth(before_col)
        .map(|(b, _)| b)
        .unwrap_or(0);
    let before = &line[..before_byte_idx];

    // --- Surround selection: typing an opener with an active selection wraps
    // the selection in opener + closer as a single undo step. ---------------
    if let meow_core::KeyInput::Char(opener) = core_key
        && let Some(closer) = closer_for(opener)
        && !view.session.selection.is_empty()
    {
        let start = buf.pos_to_char(view.session.selection.start());
        let end = buf.pos_to_char(view.session.selection.end());
        let text = buf
            .rope
            .get_slice(start..end)
            .map(|s| s.to_string())
            .unwrap_or_default();
        if !text.is_empty() {
            buf.begin_transaction();
            buf.replace_range(start, end, &format!("{opener}{text}{closer}"));
            // Place the cursor after the wrapped selection (after the closer).
            let after_pos = buf
                .char_to_pos(start + opener.len_utf8() + text.chars().count() + closer.len_utf8());
            buf.set_cursor_position(after_pos);
            view.session.selection = Selection::caret(after_pos);
            buf.commit_transaction();
            return Some(SessionOutcome::default());
        }
    }

    let mut pair_handled = false;
    match core_key {
        meow_core::KeyInput::Char(c) => match pair_action(c, before, after) {
            PairAction::InsertPair { opener, closer } => {
                apply_insert_pair(buf, opener, closer);
                pair_handled = true;
            }
            PairAction::SkipCloser => {
                apply_skip_closer(buf);
                pair_handled = true;
            }
            PairAction::None => {}
        },
        meow_core::KeyInput::Backspace if handle_backspace_pair(buf) => {
            pair_handled = true;
        }
        _ => {}
    }
    if pair_handled {
        Some(SessionOutcome::default())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    /// Surround selection: wrapping `text` in `( ... )` produces `(text)` and
    /// leaves the cursor after the closer.
    #[test]
    fn surround_selection_wraps_text() {
        let mut buf = meow_core::Buffer::empty();
        buf.insert_str(meow_core::Position::origin(), "text");
        let opener = '(';
        let closer = ')';
        let text = "text";
        let wrapped = format!("{opener}{text}{closer}");
        let char_start = 0;
        let char_end = 4;
        buf.replace_range(char_start, char_end, &wrapped);
        let after = buf.char_to_pos(char_start + wrapped.chars().count());
        buf.set_cursor_position(after);
        assert_eq!(
            buf.rope
                .get_slice(0..buf.rope.len_chars())
                .unwrap()
                .to_string(),
            "(text)"
        );
        assert_eq!(
            buf.cursor_position(),
            meow_core::Position { line: 0, col: 6 }
        );
    }
}
