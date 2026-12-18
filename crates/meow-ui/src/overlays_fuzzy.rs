//! Fuzzy-matching utilities for the file picker overlay.
//!
//! Extracted from `overlays_find.rs` to keep that module under the 300 LOC cap.

use meow_engine::workspace::FileEntry;

/// Split a workspace-relative path into its display parts for a Fuzzy Finder
/// row: `(filename, parent_directory)`.
///
/// The filename is what the eye scans; the parent directory is context. They
/// are rendered in separate columns so the same path never appears twice on
/// one row (the old layout printed `crates/meow-ui/src/view.rs` on the left
/// and `crates/meow-ui/src` on the right).
pub(crate) fn split_display_path(rel: &str) -> (String, String) {
    let path = std::path::Path::new(rel);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| rel.to_string());
    let parent = path
        .parent()
        .map(|d| d.to_string_lossy().to_string())
        .unwrap_or_default();
    (name, parent)
}

/// Simple fuzzy filter: case-insensitive substring match over workspace-relative
/// file paths (so typing `ui/view` finds `crates/meow-ui/src/view.rs`).
///
/// Recurses into child directories, so nested files are discoverable.
pub(crate) fn fuzzy_match(
    query: &str,
    root_dir: &std::path::Path,
    tree: &[FileEntry],
) -> Vec<FileEntry> {
    let mut matches: Vec<FileEntry> = Vec::new();
    let q = query.to_lowercase();
    for entry in tree {
        let rel = entry
            .path
            .strip_prefix(root_dir)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| entry.path.to_string_lossy().to_string());
        if q.is_empty() || rel.to_lowercase().contains(&q) {
            matches.push(entry.clone());
        }
        matches.extend(fuzzy_match(query, root_dir, &entry.children));
    }
    matches
}
