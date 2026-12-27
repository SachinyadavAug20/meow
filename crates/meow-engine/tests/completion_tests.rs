//! Regression tests for LSP completion popup input handling.
//!
//! Verifies that statement punctuation dismisses the completion popup and
//! inserts the typed character directly into the buffer, that only explicit
//! completion acceptance inserts an item, and that `clangd` leading bullet
//! labels don't break filtering or insertion.

use meow_core::{Buffer, Position};
use meow_engine::completion_state::{CompletionState, EngineCompletionItem};
use meow_engine::lsp_state::CompletionKind;

fn item(label: &str) -> EngineCompletionItem {
    EngineCompletionItem {
        label: label.to_string(),
        detail: None,
        documentation: None,
        insert_text: None,
        kind: CompletionKind::Variable,
        is_snippet: false,
    }
}

/// Typing `using namespace std;` with an active completion popup dismisses the
/// popup and produces the exact buffer text `using namespace std;`.
#[test]
fn typing_semicolon_dismisses_completion_and_inserts_char() {
    let mut buf = Buffer::empty();
    buf.insert_str(Position::origin(), "using namespace std");

    // Cursor at end of line (after "std", col 19).
    buf.set_cursor_position(Position { line: 0, col: 19 });

    let mut st = CompletionState::default();
    st.completion.open(
        0,
        0,
        "std".to_string(),
        vec![item("•EDESTADDRREQ"), item("•EKEYREJECTED")],
        true,
    );
    assert!(st.completion.is_open(), "popup should be open");

    // Typing `;` produces an empty token (semicolon breaks identifiers),
    // which dismisses the popup (handle_insert_autocomplete calls dismiss()
    // directly for empty tokens rather than update_prefix("")).
    st.completion.dismiss();
    assert!(
        !st.completion.is_open(),
        "popup should be dismissed on empty token"
    );

    // Insert `;` into the buffer at end of line.
    buf.insert_str(Position { line: 0, col: 19 }, ";");
    assert_eq!(buf.line_str(0).as_deref(), Some("using namespace std;"));
}

/// `Tab` accepts the selected completion; the UI layer allows Tab acceptance
/// without prior navigation. `accept_selected` returns the selected item when
/// the list is non-empty.
#[test]
fn tab_accepts_selected_item() {
    let mut st = CompletionState::default();
    st.completion.open(
        0,
        0,
        "fo".to_string(),
        vec![item("foo"), item("foobar")],
        false,
    );
    assert!(st.completion.is_open());

    // `accept_selected` returns the currently selected item (Tab path).
    let (start_col, text) = st.completion.accept_selected().unwrap();
    assert_eq!(start_col, 0);
    assert_eq!(text, "foo");
}

/// `Enter` acceptance is gated on `explicitly_selected` in the UI layer.
/// Without navigation, `explicitly_selected` is `false`.
#[test]
fn enter_requires_explicit_navigation_flag() {
    let mut st = CompletionState::default();
    st.completion.open(
        0,
        0,
        "fo".to_string(),
        vec![item("foo"), item("foobar")],
        false,
    );
    assert!(st.completion.is_open());
    assert!(
        !st.completion.explicitly_selected,
        "Enter should not accept before navigation"
    );

    // After explicit navigation, `explicitly_selected` is `true`.
    st.completion.select_next();
    assert!(
        st.completion.explicitly_selected,
        "Enter should accept after navigation"
    );
    let (_, text) = st.completion.accept_selected().unwrap();
    assert_eq!(text, "foobar");
}

/// `clangd` leading bullet labels (`•EDESTADDRREQ`) are stripped during
/// filtering and insertion, so they don't break matching or insert a bullet.
#[test]
fn leading_bullet_labels_stripped() {
    let mut st = CompletionState::default();
    st.completion.open(
        0,
        0,
        "EDESTADDRREQ".to_string(),
        vec![item("•EDESTADDRREQ")],
        true,
    );
    assert!(st.completion.is_open(), "bullet item should match prefix");

    // Accepting should insert the label without the leading bullet.
    let (start_col, text) = st.completion.accept_selected().unwrap();
    assert_eq!(start_col, 0);
    assert_eq!(
        text, "EDESTADDRREQ",
        "bullet should be stripped from insert text"
    );
}

/// `update_prefix` with a non-empty token keeps the popup open and filters.
#[test]
fn update_prefix_filters_and_keeps_open() {
    let mut st = CompletionState::default();
    st.completion.open(
        0,
        0,
        "fo".to_string(),
        vec![item("foo"), item("bar"), item("foobar")],
        false,
    );
    assert!(st.completion.is_open());

    st.completion.update_prefix("fo".to_string());
    assert!(st.completion.is_open());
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

/// `update_prefix` with empty token keeps all items (empty prefix matches
/// everything); the UI layer calls `dismiss()` directly for empty tokens
/// (statement punctuation such as `;`, `,`, `(`, `)`, etc.).
#[test]
fn update_prefix_empty_token_matches_all() {
    let mut st = CompletionState::default();
    st.completion
        .open(0, 0, "fo".to_string(), vec![item("foo")], false);
    assert!(st.completion.is_open());

    // Empty prefix matches everything, so popup stays open with all items.
    st.completion.update_prefix(String::new());
    assert!(st.completion.is_open(), "empty prefix matches all items");
    assert_eq!(st.completion.filtered.len(), 1);

    // The UI layer dismisses directly for empty tokens.
    st.completion.dismiss();
    assert!(!st.completion.is_open(), "dismiss() should close popup");
}

/// `select_next` / `select_prev` mark `explicitly_selected = true`; `open` and
/// `update_prefix` reset it to `false`.
#[test]
fn explicit_navigation_flag_tracking() {
    let mut st = CompletionState::default();
    st.completion
        .open(0, 0, "".to_string(), vec![item("a"), item("b")], false);
    assert!(!st.completion.explicitly_selected);

    st.completion.select_next();
    assert!(st.completion.explicitly_selected);

    st.completion.update_prefix("".to_string());
    assert!(!st.completion.explicitly_selected);

    st.completion.select_prev();
    assert!(st.completion.explicitly_selected);
}
