//! Pure IntelliSense state owned by `EditorSession`.
//!
//! Zero IO, zero threads, zero `gpui`/`meow-lsp`/`tokio` dependencies. Holds
//! the completion popup state, signature help state, and rename dialog state,
//! plus a pure `apply_text_edits` helper that applies a set of text edits as a
//! single atomic undo group. The UI layer (`meow-ui`) owns the `LspManager` and
//! drives this state from here.

use meow_core::Buffer;

pub use crate::completion_popup::{CompletionPopupState, EngineCompletionItem, TextEdit};
pub use crate::rename_dialog::{RenameDialogState, word_at};
pub use crate::signature_help::SignatureHelpState;

/// Pure LSP state aggregate owned by `EditorSession`.
#[derive(Debug, Clone, Default)]
pub struct CompletionState {
    pub completion: CompletionPopupState,
    pub signature: SignatureHelpState,
    pub rename: RenameDialogState,
}

/// Apply a set of text edits to `buffer` as a single atomic undo group.
///
/// Edits are applied in reverse document order (bottom-to-top,
/// right-to-left) by absolute char index so earlier offsets never shift.
/// `start_line`/`start_char` and `end_line`/`end_char` are Rust `char` column
/// indices on their respective lines and are converted to absolute rope
/// indices before applying. Out-of-range positions are clamped safely.
pub fn apply_text_edits(buffer: &mut Buffer, edits: Vec<TextEdit>) {
    let mut abs_edits: Vec<(usize, usize, String)> = Vec::new();
    for edit in edits {
        let start_abs = buffer.pos_to_char(meow_core::Position {
            line: edit.start_line,
            col: edit.start_char,
        });
        let end_abs = buffer.pos_to_char_inclusive(meow_core::Position {
            line: edit.end_line,
            col: edit.end_char,
        });
        abs_edits.push((start_abs, end_abs, edit.new_text));
    }
    // Sort in reverse document order so earlier offsets never shift.
    abs_edits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    buffer.begin_transaction();
    for (start, end, new_text) in abs_edits {
        buffer.replace_range(start, end, &new_text);
    }
    buffer.commit_transaction();
}

#[cfg(test)]
mod tests {
    use super::*;
    use meow_core::Position;

    fn item(label: &str) -> EngineCompletionItem {
        EngineCompletionItem {
            label: label.to_string(),
            detail: None,
            documentation: None,
            insert_text: None,
            kind: crate::lsp_state::CompletionKind::Variable,
            is_snippet: false,
        }
    }

    #[test]
    fn open_and_filter_prefix() {
        let mut st = CompletionState::default();
        st.completion.open(
            0,
            0,
            "fo".to_string(),
            vec![item("foo"), item("bar"), item("foobar")],
            false,
        );
        assert!(st.completion.visible);
        let labels: Vec<String> = st
            .completion
            .filtered
            .iter()
            .map(|i| st.completion.items[*i].label.clone())
            .collect();
        assert!(labels.contains(&"foo".to_string()));
        assert!(labels.contains(&"foobar".to_string()));
        assert!(!labels.contains(&"bar".to_string()));
    }

    #[test]
    fn select_next_wraps_around() {
        let mut st = CompletionState::default();
        st.completion.open(
            0,
            0,
            "".to_string(),
            vec![item("a"), item("b"), item("c")],
            false,
        );
        st.completion.select_next();
        assert_eq!(st.completion.selected, 1);
        st.completion.select_prev();
        assert_eq!(st.completion.selected, 0);
        st.completion.select_prev(); // wrap to last
        assert_eq!(st.completion.selected, 2);
    }

    #[test]
    fn accept_selected_strips_snippet_markers() {
        let mut st = CompletionState::default();
        st.completion.open(
            0,
            3,
            "fo".to_string(),
            vec![EngineCompletionItem {
                label: "foo".to_string(),
                insert_text: Some("foo(${1:arg})$0".to_string()),
                ..Default::default()
            }],
            false,
        );
        let (start_col, text) = st.completion.accept_selected().unwrap();
        assert_eq!(start_col, 3);
        assert_eq!(text, "foo(arg)");
    }

    #[test]
    fn update_prefix_dismisses_on_empty_match() {
        let mut st = CompletionState::default();
        st.completion.open(
            0,
            0,
            "fo".to_string(),
            vec![item("foo"), item("foobar")],
            false,
        );
        assert!(st.completion.is_open());
        // A prefix matching nothing dismisses the popup (empty filter match).
        st.completion.update_prefix("zzz".to_string());
        assert!(
            !st.completion.visible,
            "popup should auto-dismiss on empty match"
        );
        assert!(!st.completion.is_open());
    }

    #[test]
    fn dismiss_hides_popup_and_clears_filtered() {
        let mut st = CompletionState::default();
        st.completion
            .open(0, 0, "".to_string(), vec![item("foo")], false);
        assert!(st.completion.is_open());
        st.completion.dismiss();
        assert!(!st.completion.visible);
        assert!(st.completion.filtered.is_empty());
        assert!(!st.completion.is_open());
    }

    #[test]
    fn apply_text_edits_reverse_order() {
        let mut buf = Buffer::empty();
        buf.insert_str(Position::origin(), "abcdef");
        apply_text_edits(
            &mut buf,
            vec![
                TextEdit {
                    start_line: 0,
                    start_char: 0,
                    end_line: 0,
                    end_char: 3,
                    new_text: "X".to_string(),
                },
                TextEdit {
                    start_line: 0,
                    start_char: 3,
                    end_line: 0,
                    end_char: 6,
                    new_text: "Y".to_string(),
                },
            ],
        );
        assert_eq!(buf.line_str(0).as_deref(), Some("XY"));
    }

    #[test]
    fn rename_open_and_dismiss() {
        let mut st = CompletionState::default();
        st.rename.open("foo_bar".to_string(), 2, 5);
        assert!(st.rename.visible);
        assert_eq!(st.rename.input, "foo_bar");
        assert_eq!(st.rename.cursor, 7);
        st.rename.dismiss();
        assert!(!st.rename.visible);
    }
}
