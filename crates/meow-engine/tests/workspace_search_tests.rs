use meow_engine::workspace::{FileEntry, Workspace};
use meow_engine::workspace_search::{find_before, find_from, fuzzy_match_files};
use std::path::PathBuf;

fn file(path: &str) -> FileEntry {
    FileEntry {
        path: PathBuf::from(path),
        name: std::path::Path::new(path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string(),
        is_dir: false,
        open: false,
        children: Vec::new(),
    }
}

fn dir(path: &str, children: Vec<FileEntry>) -> FileEntry {
    let mut d = file(path);
    d.is_dir = true;
    d.children = children;
    d
}

fn workspace(tree: Vec<FileEntry>) -> Workspace {
    let mut ws = Workspace::new();
    ws.root_dir = Some(PathBuf::from("/workspace"));
    ws.file_tree = tree;
    ws
}

#[test]
fn matches_workspace_relative_path() {
    let ws = workspace(vec![file("/workspace/crates/meow-ui/src/view.rs")]);
    assert_eq!(
        fuzzy_match_files(&ws, "meow-ui/src"),
        vec![PathBuf::from("/workspace/crates/meow-ui/src/view.rs")]
    );
}

#[test]
fn excludes_directories() {
    let ws = workspace(vec![
        dir("/workspace/crates", vec![file("/workspace/crates/lib.rs")]),
        dir("/workspace/target", vec![]),
    ]);
    assert_eq!(
        fuzzy_match_files(&ws, ""),
        vec![PathBuf::from("/workspace/crates/lib.rs")],
        "directories must never be picker rows"
    );
    assert!(
        fuzzy_match_files(&ws, "crates")
            .iter()
            .all(|p| !p.ends_with("crates")),
        "a matching directory must not appear in the list"
    );
}

#[test]
fn empty_query_lists_all_files_in_order() {
    let ws = workspace(vec![
        file("/workspace/a.rs"),
        dir("/workspace/sub", vec![file("/workspace/sub/b.rs")]),
    ]);
    assert_eq!(
        fuzzy_match_files(&ws, ""),
        vec![
            PathBuf::from("/workspace/a.rs"),
            PathBuf::from("/workspace/sub/b.rs")
        ]
    );
}

/// Empty pattern must never match — `find_from` returns `None` to avoid
/// an infinite loop in callers that re-search from the match end.
#[test]
fn find_from_empty_pattern_returns_none() {
    assert_eq!(find_from("hello", "", 0, true), None);
    assert_eq!(find_from("hello", "", 0, false), None);
}

/// Empty pattern must never match — `find_before` returns `None`.
#[test]
fn find_before_empty_pattern_returns_none() {
    assert_eq!(find_before("hello", "", 3, true), None);
    assert_eq!(find_before("hello", "", 3, false), None);
}

/// Case-insensitive forward search for Turkish `İ` (U+0130, 2 bytes,
/// lowercases to `i\u{307}`, 3 bytes) must not panic on a non-char
/// boundary and must return the correct character column.
#[test]
fn find_from_case_insensitive_turkish_i() {
    // "İstanbul" — İ is 2 bytes (0xC4 0xB0), the rest are ASCII.
    let line = "İstanbul";
    // `İ` lowercases to `i\u{307}`, so searching for `i` matches char 0.
    let col = find_from(line, "i", 0, false).expect("should match 'i'");
    assert_eq!(col, 0, "char column of 'i' match in 'İstanbul'");
    // Searching for `İ` itself matches char 0.
    let col = find_from(line, "İ", 0, false).expect("should match 'İ'");
    assert_eq!(col, 0, "char column of 'İ' match in 'İstanbul'");
}

/// Case-insensitive forward search for `ß` (U+00DF) must not panic or
/// drift. `ß` is at char 4 in "Straße"; searching for `ß` case-insensitively
/// finds it at the correct column.
#[test]
fn find_from_case_insensitive_sharp_s() {
    let line = "Straße";
    let col = find_from(line, "ß", 0, false).expect("should match 'ß'");
    assert_eq!(col, 4, "char column of 'ß' match in 'Straße'");
}

/// Case-insensitive forward search for emoji must not panic.
#[test]
fn find_from_case_insensitive_emoji() {
    let line = "hello 🦀 world";
    let col = find_from(line, "world", 0, false).expect("should match");
    assert!(col > 0, "emoji should not break column calculation");
}

/// Case-insensitive backward search for Turkish `İ` must not panic.
#[test]
fn find_before_case_insensitive_turkish_i() {
    let line = "İstanbul";
    let col = find_before(line, "i", 8, false).expect("should match");
    assert!(
        col < 8,
        "backward search should find a match before position 8"
    );
}

/// Case-insensitive backward search for `ß` must not panic or drift.
#[test]
fn find_before_case_insensitive_sharp_s() {
    let line = "Straße";
    let col = find_before(line, "ß", 6, false).expect("should match");
    assert_eq!(col, 4, "backward char column of 'ß' in 'Straße'");
}
