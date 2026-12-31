//! Unit tests for Fuzzy Finder path matching and row formatting.

use crate::overlays::overlays_fuzzy::{fuzzy_match, split_display_path};
use meow_engine::workspace::FileEntry;

fn entry(path: &str, is_dir: bool) -> FileEntry {
    FileEntry {
        path: std::path::PathBuf::from(path),
        name: std::path::Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string()),
        is_dir,
        open: false,
        children: Vec::new(),
    }
}

#[test]
fn fuzzy_match_matches_workspace_relative_path() {
    let root = std::path::Path::new("/workspace");
    let tree = vec![entry("/workspace/crates/meow-ui/src/view.rs", false)];
    let matches = fuzzy_match("meow-ui/src", root, &tree);
    assert_eq!(matches.len(), 1, "should match relative path meow-ui/src");
}

#[test]
fn fuzzy_match_does_not_match_on_filename_alone_when_path_differs() {
    let root = std::path::Path::new("/workspace");
    let tree = vec![entry("/workspace/other/view.rs", false)];
    let matches = fuzzy_match("meow-ui/src", root, &tree);
    assert_eq!(matches.len(), 0, "should not match non-relative query");
}

#[test]
fn fuzzy_match_empty_query_matches_all() {
    let root = std::path::Path::new("/workspace");
    let tree = vec![
        entry("/workspace/a.rs", false),
        entry("/workspace/b.rs", false),
    ];
    let matches = fuzzy_match("", root, &tree);
    assert_eq!(matches.len(), 2, "empty query matches all");
}

/// Regression: a row must show the basename on the left and only the
/// parent directory on the right — never the full path twice.
#[test]
fn split_display_path_separates_basename_from_parent_without_duplication() {
    let (name, parent) = split_display_path("crates/meow-core/src/syntax/rust.rs");
    assert_eq!(name, "rust.rs");
    assert_eq!(parent, "crates/meow-core/src/syntax");
    assert!(
        !parent.contains(&name),
        "parent column must not repeat the filename"
    );
    assert!(
        !name.contains('/'),
        "filename column must not repeat any directory"
    );
}

#[test]
fn split_display_path_handles_root_level_files() {
    let (name, parent) = split_display_path("README.md");
    assert_eq!(name, "README.md");
    assert_eq!(parent, "", "root-level files have no parent column");
}
