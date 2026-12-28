//! Tests for find & replace: case-sensitive, regex, replace_current,
//! replace_all single-transaction undo.

use meow_core::{Language, Position};
use meow_engine::find_replace::FindReplaceState;

fn test_buffer(text: &str) -> meow_core::Buffer {
    let mut buf = meow_core::Buffer::empty();
    buf.language = Language::PlainText;
    buf.insert_str(Position::origin(), text);
    buf
}

#[test]
fn find_all_case_insensitive() {
    let buf = test_buffer("Hello hello HELLO");
    let mut state = FindReplaceState {
        query: "hello".into(),
        ..Default::default()
    };
    assert_eq!(state.find_all(&buf), 3);
    assert_eq!(state.active_index, Some(0));
    assert_eq!(state.matches[0].text, "Hello");
    assert_eq!(state.matches[1].text, "hello");
    assert_eq!(state.matches[2].text, "HELLO");
}

#[test]
fn find_all_case_sensitive() {
    let buf = test_buffer("Hello hello");
    let mut state = FindReplaceState {
        query: "hello".into(),
        case_sensitive: true,
        ..Default::default()
    };
    assert_eq!(state.find_all(&buf), 1);
    assert_eq!(state.matches[0].text, "hello");
}

#[test]
fn find_all_regex() {
    let buf = test_buffer("abc123 def456");
    let mut state = FindReplaceState {
        query: r"\d+".into(),
        use_regex: true,
        ..Default::default()
    };
    assert_eq!(state.find_all(&buf), 2);
    assert_eq!(state.matches[0].text, "123");
    assert_eq!(state.matches[1].text, "456");
}

#[test]
fn next_prev_match_wrap() {
    let buf = test_buffer("one two three");
    let mut state = FindReplaceState {
        query: "[a-z]+".into(),
        use_regex: true,
        ..Default::default()
    };
    state.find_all(&buf);
    assert_eq!(state.active_index, Some(0));
    state.next_match();
    assert_eq!(state.active_index, Some(1));
    state.next_match();
    assert_eq!(state.active_index, Some(2));
    state.next_match();
    assert_eq!(state.active_index, Some(0));
    state.prev_match();
    assert_eq!(state.active_index, Some(2));
}

#[test]
fn replace_current_changes_buffer() {
    let mut buf = test_buffer("cat cat cat");
    let mut state = FindReplaceState {
        query: "cat".into(),
        replacement: "dog".into(),
        ..Default::default()
    };
    state.find_all(&buf);
    assert_eq!(state.match_count(), 3);
    let replaced = state.replace_current(&mut buf);
    assert_eq!(replaced, Some("cat".into()));
    // "dog" doesn't match "cat", so only 2 matches remain
    assert_eq!(state.match_count(), 2);
}

#[test]
fn replace_all_single_transaction() {
    let mut buf = test_buffer("cat cat cat");
    let mut state = FindReplaceState {
        query: "cat".into(),
        replacement: "dog".into(),
        ..Default::default()
    };
    state.find_all(&buf);
    let count = state.replace_all(&mut buf);
    assert_eq!(count, 3);
    assert_eq!(state.match_count(), 0);
    // Verify buffer content directly
    let content: String = (0..buf.line_count())
        .filter_map(|l| buf.line_str(l))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(content, "dog dog dog");
    // Undo restores original (single undo transaction)
    buf.undo();
    let content: String = (0..buf.line_count())
        .filter_map(|l| buf.line_str(l))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(content, "cat cat cat");
}

#[test]
fn empty_query_no_matches() {
    let buf = test_buffer("hello");
    let mut state = FindReplaceState {
        query: "".into(),
        ..Default::default()
    };
    assert_eq!(state.find_all(&buf), 0);
    assert!(state.active_index.is_none());
}

#[test]
fn invalid_regex_no_matches() {
    let buf = test_buffer("hello");
    let mut state = FindReplaceState {
        query: "[invalid".into(),
        use_regex: true,
        ..Default::default()
    };
    assert_eq!(state.find_all(&buf), 0);
}

#[test]
fn match_span_positions() {
    let buf = test_buffer("foo bar foo");
    let mut state = FindReplaceState {
        query: "foo".into(),
        ..Default::default()
    };
    state.find_all(&buf);
    assert_eq!(state.matches.len(), 2);
    assert_eq!(state.matches[0].start, Position::new(0, 0));
    assert_eq!(state.matches[0].end, Position::new(0, 3));
    assert_eq!(state.matches[1].start, Position::new(0, 8));
    assert_eq!(state.matches[1].end, Position::new(0, 11));
}

/// Case-insensitive literal search must not panic on Unicode characters whose
/// lowercase form has a different byte length (İ, ß, Σ). The key regression
/// guard is that `find_all` completes without a byte-offset slicing panic.
#[test]
fn case_insensitive_unicode_no_panic() {
    // "İ" (U+0130) lowercases to "i̇" (i + combining dot above, 2 bytes).
    // "ß" (U+00DF) lowercases to "ß" (itself, 2 bytes).
    // "Σ" (U+03A3) lowercases to "σ" or "ς" (2 bytes).
    let buf = test_buffer("İNDİAN\nMAßE\nΣUM");
    let mut state = FindReplaceState {
        query: "i".into(),
        case_sensitive: false,
        ..Default::default()
    };
    // Must not panic on multi-byte UTF-8 with case-insensitive matching.
    let _count = state.find_all(&buf);
    // Also test a plain ASCII query for a positive match.
    let mut state2 = FindReplaceState {
        query: "E".into(),
        case_sensitive: false,
        ..Default::default()
    };
    assert_eq!(state2.find_all(&buf), 1);
}

/// EOL boundary: a match ending at end of line must use inclusive end
/// conversion so replace_current doesn't clip the last character.
#[test]
fn replace_current_eol_boundary() {
    let mut buf = test_buffer("hello\nworld");
    let mut state = FindReplaceState {
        query: "hello".into(),
        replacement: "hi".into(),
        ..Default::default()
    };
    state.find_all(&buf);
    assert_eq!(state.match_count(), 1);
    // "hello" ends at col 5 which is line_len (EOL). pos_to_char_inclusive
    // must be used so the end isn't clamped to col 4.
    let replaced = state.replace_current(&mut buf);
    assert_eq!(replaced, Some("hello".into()));
    assert_eq!(buf.line_str(0).as_deref(), Some("hi"));
}

#[test]
fn find_all_whole_word() {
    let buf = test_buffer("cat cats cat");
    let mut state = FindReplaceState {
        query: "cat".into(),
        whole_word: true,
        ..Default::default()
    };
    assert_eq!(state.find_all(&buf), 2);
    assert_eq!(state.matches[0].text, "cat");
    assert_eq!(state.matches[1].text, "cat");
}

#[test]
fn find_all_whole_word_no_partial() {
    let buf = test_buffer("cats");
    let mut state = FindReplaceState {
        query: "cat".into(),
        whole_word: true,
        ..Default::default()
    };
    assert_eq!(state.find_all(&buf), 0);
}

#[test]
fn find_all_whole_word_boundaries() {
    let buf = test_buffer("cat_cat cat");
    let mut state = FindReplaceState {
        query: "cat".into(),
        whole_word: true,
        ..Default::default()
    };
    // "cat" in "cat_cat" is not a whole word (undrscore is a word char);
    // the standalone "cat" is.
    assert_eq!(state.find_all(&buf), 1);
}

/// Multi-byte UTF-8 in the middle of text must not cause byte-offset panics.
#[test]
fn find_replace_multibyte_utf8() {
    let buf = test_buffer("café\nnaïve\nrésumé");
    let mut state = FindReplaceState {
        query: "é".into(),
        case_sensitive: false,
        ..Default::default()
    };
    let count = state.find_all(&buf);
    assert_eq!(count, 3);
    assert_eq!(state.matches[0].text, "é");
    assert_eq!(state.matches[1].text, "é");
    assert_eq!(state.matches[2].text, "é");
    // Columns should be char positions, not byte offsets.
    // "café" = c(0) a(1) f(2) é(3), so col 3.
    assert_eq!(state.matches[0].start, Position::new(0, 3));
    assert_eq!(state.matches[0].end, Position::new(0, 4));
}
