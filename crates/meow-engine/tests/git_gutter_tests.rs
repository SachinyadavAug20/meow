//! Integration tests for `meow_engine::git_gutter`. No live network or git
//! repository required for the diff/hunk tests.

use meow_engine::git_gutter::{
    GitLineChange, compute_line_diff, fetch_head_content, next_hunk_line, prev_hunk_line,
};

#[test]
fn added_modified_deleted_classified() {
    let changes = compute_line_diff("a\nb\nc\n", "a\nB\nc\n");
    assert_eq!(changes.get(&1), Some(&GitLineChange::Modified));
    assert_eq!(changes.len(), 1);

    let changes = compute_line_diff("", "hello\n");
    assert_eq!(changes.get(&0), Some(&GitLineChange::Added));

    let changes = compute_line_diff("a\nb\nc\n", "a\nc\n");
    assert_eq!(changes.get(&1), Some(&GitLineChange::DeletedBelow));
}

#[test]
fn unchanged_file_yields_empty_map() {
    assert!(compute_line_diff("a\nb\nc\n", "a\nb\nc\n").is_empty());
}

#[test]
fn over_ten_thousand_lines_returns_empty() {
    let head: String = (0..10_001).map(|i| format!("{i}\n")).collect();
    let cur: String = (0..10_001).map(|i| format!("{i}\n")).collect();
    assert!(compute_line_diff(&head, &cur).is_empty());
}

#[test]
fn next_and_prev_hunk_navigation() {
    let changes = compute_line_diff("a\nb\nc\nd\ne\n", "a\nB\nc\nD\ne\n");
    assert_eq!(next_hunk_line(&changes, 0), Some(1));
    assert_eq!(next_hunk_line(&changes, 1), Some(3));
    assert_eq!(next_hunk_line(&changes, 3), None);
    assert_eq!(prev_hunk_line(&changes, 4), Some(3));
    assert_eq!(prev_hunk_line(&changes, 3), Some(1));
    assert_eq!(prev_hunk_line(&changes, 1), None);
}

#[test]
fn hunk_skips_contiguous_lines() {
    let changes = compute_line_diff("a\n", "a\nx\ny\nz\nb\n");
    assert_eq!(changes.len(), 4);
    assert_eq!(next_hunk_line(&changes, 0), Some(1));
    assert_eq!(next_hunk_line(&changes, 1), None);
    assert_eq!(prev_hunk_line(&changes, 5), Some(1));
    assert_eq!(prev_hunk_line(&changes, 4), None);
}

#[test]
fn fetch_head_content_none_outside_git_repo() {
    let root = std::env::temp_dir();
    let path = root.join("definitely-not-a-tracked-file-12345.rs");
    assert!(fetch_head_content(&root, &path).is_none());
}
