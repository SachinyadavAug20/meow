//! Tests for [`crate::tools::diff::unified_diff`].

use std::path::Path;

use super::*;

#[test]
fn identical_produces_empty() {
    assert!(unified_diff(Path::new("a.rs"), "x\n", "x\n").is_empty());
}

#[test]
fn single_line_replace() {
    let d = unified_diff(Path::new("a.rs"), "old\n", "new\n");
    assert!(d.contains("-old"));
    assert!(d.contains("+new"));
}

#[test]
fn top_edit_keeps_context() {
    let d = unified_diff(
        Path::new("a.rs"),
        "line one\nline two\nline three\n",
        "LINE ONE\nline two\nline three\n",
    );
    assert!(d.contains("-line one"));
    assert!(d.contains("+LINE ONE"));
    assert!(d.contains(" line two"));
    assert!(d.contains(" line three"));
}

#[test]
fn bottom_edit_keeps_context() {
    let d = unified_diff(Path::new("a.rs"), "a\nb\nc\n", "a\nb\nC\n");
    assert!(d.contains("-c"));
    assert!(d.contains("+C"));
    assert!(d.contains(" a"));
    assert!(d.contains(" b"));
}

#[test]
fn middle_edit_with_context() {
    let d = unified_diff(Path::new("a.rs"), "1\n2\n3\n4\n5\n", "1\n2\nTHREE\n4\n5\n");
    assert!(d.contains("-3"));
    assert!(d.contains("+THREE"));
    assert!(d.contains(" 2"));
    assert!(d.contains(" 4"));
}

#[test]
fn multi_hunk_large_file_merged_within_3_context() {
    let d = unified_diff(
        Path::new("a.rs"),
        "a\nb\nc\nd\ne\nf\ng\n",
        "A\nb\nc\nd\ne\nF\ng\n",
    );
    assert!(d.contains("-a"));
    assert!(d.contains("+A"));
    assert!(d.contains("-f"));
    assert!(d.contains("+F"));
    let headers = d.lines().filter(|l| l.starts_with("@@ ")).count();
    assert!((1..=2).contains(&headers));
}

#[test]
fn insertion_at_start() {
    let d = unified_diff(Path::new("a.rs"), "b\nc\n", "X\nb\nc\n");
    assert!(d.contains("+X"));
    assert!(d.contains(" b"));
    assert!(d.contains(" c"));
    assert!(!d.lines().any(|l| l.starts_with('-') && l != "--- a/a.rs"));
}

#[test]
fn deletion_at_end() {
    let d = unified_diff(Path::new("a.rs"), "a\nb\nc\n", "a\nb\n");
    assert!(d.contains("-c"));
    assert!(d.contains(" a"));
    assert!(d.contains(" b"));
}

#[test]
fn hunk_offsets_are_correct() {
    let d = unified_diff(
        Path::new("a.rs"),
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n",
        "1\n2\n3\n4\n5\n6\n7\n8\n9\nTEN\n",
    );
    assert!(d.contains("-10"));
    assert!(d.contains("+TEN"));
    let header = d
        .lines()
        .find(|l| l.starts_with("@@ "))
        .expect("a hunk header");
    assert!(header.contains("-7,4"), "unexpected header: {header}");
    assert!(header.contains("+7,4"), "unexpected header: {header}");
}
