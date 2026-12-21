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
/// right-to-left) by char index so earlier offsets never shift. `start_char`
/// and `end_char` are Rust `char` column indices on the edit's line.
pub fn apply_text_edits(buffer: &mut Buffer, edits: Vec<TextEdit>) {
    let mut edits = edits;
    edits.sort_by(|a, b| {
        b.start_char
            .cmp(&a.start_char)
            .then_with(|| b.end_char.cmp(&a.end_char))
    });
    buffer.begin_transaction();
    for edit in edits {
        buffer.replace_range(edit.start_char, edit.end_char, &edit.new_text);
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
    fn apply_text_edits_reverse_order() {
        let mut buf = Buffer::empty();
        buf.insert_str(Position::origin(), "abcdef");
        apply_text_edits(
            &mut buf,
            vec![
                TextEdit {
                    start_char: 0,
                    end_char: 3,
                    new_text: "X".to_string(),
                },
                TextEdit {
                    start_char: 3,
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
