//! Live inline tree filtering for the File Explorer.
//!
//! Given a flattened `FileExplorer` item list, compute the set of visible row
//! indexes: entries whose path matches the filter (case-insensitive substring
//! on the file name), plus every ancestor directory of a matching file so the
//! match stays reachable. When the filter is empty, all currently expanded
//! entries are visible.

use crate::explorer::FileExplorer;

/// Compute the visible row indexes for the current filter.
///
/// Returns indexes into `explorer.items`. When the filter is empty, returns
/// every index of an expanded-or-top-level entry (the rendered tree). When
/// non-empty, returns matching files/folders plus all ancestors of matching
/// files, in the original flattened (depth-first) order.
pub fn visible_row_indexes(explorer: &FileExplorer) -> Vec<usize> {
    let filter = explorer.filter.trim();
    if filter.is_empty() {
        // No filter: show top-level items plus expanded directories' children
        // as encoded by the flattened `items` list (children only appear after
        // an expanded parent in `scan_dir`).
        return (0..explorer.items.len()).collect();
    }

    let needle = filter.to_lowercase();
    let mut matches: Vec<usize> = Vec::new();

    for (i, item) in explorer.items.iter().enumerate() {
        let name = item.name.to_lowercase();
        if name.contains(&needle) {
            matches.push(i);
        }
    }

    if matches.is_empty() {
        return Vec::new();
    }

    // Always keep ancestor folders of matching files so a deep match remains
    // reachable. Collect ancestors of each matched item.
    let mut keep: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for &i in &matches {
        let item = &explorer.items[i];
        keep.insert(i);
        // Walk up to find ancestor directories in the flattened (depth-first)
        // list: the parent of a node is the nearest preceding item at one
        // shallower depth. Scan backwards from the match, inserting each
        // ancestor until depth 0 is reached. Top-level items (depth 0) have no
        // ancestors, so the walk body simply never runs.
        let mut depth = item.depth;
        let mut j = i.saturating_sub(1);
        while depth > 0 {
            if explorer.items[j].depth == depth - 1 {
                keep.insert(j);
                depth -= 1;
            }
            if j == 0 {
                break;
            }
            j -= 1;
        }
    }

    let mut visible: Vec<usize> = keep.into_iter().collect();
    visible.sort_unstable();
    visible
}

/// Build a small temp-dir tree with `sub` and `sub/deep` expanded:
/// ```text
/// root/
///   alpha.rs
///   sub/          (expanded)
///     beta.rs
///     deep/       (expanded)
///       gamma.rs
///   other.txt
/// ```
#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    /// Build a small temp-dir tree with `sub` and `sub/deep` expanded:
    /// ```text
    /// root/
    ///   alpha.rs
    ///   sub/          (expanded)
    ///     beta.rs
    ///     deep/       (expanded)
    ///       gamma.rs
    ///   other.txt
    /// ```
    fn make_tree_explorer() -> FileExplorer {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("meow-explorer-filter-test-{n}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub/deep")).unwrap();
        std::fs::File::create(dir.join("alpha.rs")).unwrap();
        std::fs::File::create(dir.join("sub/beta.rs")).unwrap();
        std::fs::File::create(dir.join("sub/deep/gamma.rs")).unwrap();
        std::fs::File::create(dir.join("other.txt")).unwrap();

        let mut expanded = HashSet::new();
        expanded.insert(dir.join("sub"));
        expanded.insert(dir.join("sub/deep"));
        let items = crate::explorer_tree::scan_dir(&dir, 0, &expanded);
        FileExplorer {
            root: dir,
            items,
            selected: 0,
            expanded,
            prompt: None,
            filter: String::new(),
        }
    }
    use super::*;

    #[test]
    fn empty_filter_shows_all() {
        let ex = make_tree_explorer();
        let visible = visible_row_indexes(&ex);
        assert_eq!(visible, (0..ex.items.len()).collect::<Vec<_>>());
    }

    #[test]
    fn no_match_returns_empty() {
        let mut ex = make_tree_explorer();
        ex.filter = "zzz_nonexistent_qwerty.rs".to_string();
        assert!(visible_row_indexes(&ex).is_empty());
    }

    #[test]
    fn filter_matches_case_insensitive() {
        let mut ex = make_tree_explorer();
        ex.filter = "RS".to_string();
        let visible = visible_row_indexes(&ex);
        assert!(!visible.is_empty());
        assert!(visible.iter().any(|&i| ex.items[i].name.ends_with(".rs")));
    }

    #[test]
    fn filter_keeps_ancestor_folders_reachable() {
        let mut ex = make_tree_explorer();
        ex.filter = "gamma.rs".to_string();
        let visible = visible_row_indexes(&ex);
        let names: Vec<&str> = visible.iter().map(|&i| ex.items[i].name.as_str()).collect();
        eprintln!("NAMES: {:?}", names);
        // gamma.rs itself and its ancestors (sub, deep) must all be visible.
        assert!(names.contains(&"gamma.rs"));
        assert!(names.contains(&"sub"));
        assert!(names.contains(&"deep"));
        // Visible order must be depth-first: sub -> deep -> gamma.rs.
        let sub = names.iter().position(|n| *n == "sub").unwrap();
        let deep = names.iter().position(|n| *n == "deep").unwrap();
        let gamma = names.iter().position(|n| *n == "gamma.rs").unwrap();
        assert!(sub < deep && deep < gamma);
    }
}
