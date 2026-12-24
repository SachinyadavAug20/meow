//! Integration tests for [`crate::brackets`] (pure bracket matching).
//!
//! Exercises the public API: `find_matching_bracket`, `find_adjacent_bracket_match`
//! and [`BracketMatch`].

use meow_core::brackets::{
    BracketMatch, SCAN_WINDOW, find_adjacent_bracket_match, find_matching_bracket,
};

#[test]
fn match_simple_paren() {
    let lines = ["foo(bar)", "baz"];
    let m = find_matching_bracket(&lines, 0, 3).unwrap();
    assert_eq!(m.open, (0, 3));
    assert_eq!(m.close, (0, 7));
}

#[test]
fn match_nested_brackets() {
    let lines = ["{ [ ( ) ] }"];
    let m = find_matching_bracket(&lines, 0, 0).unwrap();
    assert_eq!(m.open, (0, 0));
    assert_eq!(m.close, (0, 10));
}

#[test]
fn match_closer_backward() {
    let lines = ["{ [ ( ) ] }"];
    let m = find_matching_bracket(&lines, 0, 10).unwrap();
    assert_eq!(m.open, (0, 0));
    assert_eq!(m.close, (0, 10));
}

#[test]
fn no_bracket_at_position() {
    let lines = ["foobar"];
    assert!(find_matching_bracket(&lines, 0, 2).is_none());
}

#[test]
fn adjacent_checks_left_neighbor() {
    let lines = ["foo(bar)"];
    // Col 4 is 'b' (not a bracket); left neighbor col 3 is '(' which matches.
    let m = find_matching_bracket(&lines, 0, 4).unwrap();
    assert_eq!(m.open, (0, 3));
    assert_eq!(m.close, (0, 7));
}

#[test]
fn bracket_in_string_skipped() {
    let lines = ["let s = \"foo)bar\"; baz(qux)"];
    // The ')' inside the string is skipped; the opener '(' at col 22
    // matches the closer at col 26.
    let m = find_matching_bracket(&lines, 0, 22).unwrap();
    assert_eq!(m.open, (0, 22));
    assert_eq!(m.close, (0, 26));
}

#[test]
fn bracket_in_line_comment_skipped() {
    let lines = ["foo(bar) // )"];
    // The ')' inside the `//` comment is skipped; '(' at col 3 matches
    // the real closer at col 7.
    let m = find_matching_bracket(&lines, 0, 7).unwrap();
    assert_eq!(m.open, (0, 3));
    assert_eq!(m.close, (0, 7));
}

#[test]
fn multi_line_match() {
    let lines = ["foo(", "    bar", ")"];
    let m = find_matching_bracket(&lines, 0, 3).unwrap();
    assert_eq!(m.open, (0, 3));
    assert_eq!(m.close, (2, 0));
}

#[test]
fn unbalanced_no_match() {
    let lines = ["foo(bar"];
    assert!(find_matching_bracket(&lines, 0, 3).is_none());
}

#[test]
fn find_adjacent_exact_position_only() {
    let lines = ["foo(bar)"];
    // Col 5 is 'a' — no bracket exactly there, so None (no left-shift).
    assert!(find_adjacent_bracket_match(&lines, 0, 5).is_none());
    // Col 3 is '(' — matches closer at col 7.
    let m = find_adjacent_bracket_match(&lines, 0, 3).unwrap();
    assert_eq!(m.open, (0, 3));
    assert_eq!(m.close, (0, 7));
}

#[test]
fn scan_window_bound() {
    // Opener on line 0, closer far beyond SCAN_WINDOW — no match.
    let mut lines: Vec<String> = Vec::new();
    lines.push("foo(".to_string());
    for _ in 0..SCAN_WINDOW + 10 {
        lines.push("".to_string());
    }
    lines.push(")".to_string());
    let lines: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
    assert!(find_matching_bracket(&lines, 0, 3).is_none());
}

#[test]
fn bracket_match_fields() {
    let m = BracketMatch {
        open: (1, 2),
        close: (3, 4),
    };
    assert_eq!(m.open, (1, 2));
    assert_eq!(m.close, (3, 4));
}
