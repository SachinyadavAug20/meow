use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Names skipped when scanning directories for the explorer / grep / finder.
pub(super) const IGNORED: &[&str] = &[".git", "target", "node_modules", ".DS_Store", "tmp_qa"];

/// Recursively scan `dir` into a flattened list of `ExplorerItem`s.
///
/// Directories are listed before files, both sorted alphabetically. Entries
/// matching `IGNORED` are skipped. Only directories present in `expanded` are
/// recursed into.
pub(super) fn scan_dir(
    dir: &Path,
    depth: usize,
    expanded: &HashSet<PathBuf>,
) -> Vec<crate::explorer::ExplorerItem> {
    let mut items: Vec<crate::explorer::ExplorerItem> = Vec::new();
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return items;
    };

    let mut entries: Vec<_> = read_dir
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name();
            let name_str = name.to_string_lossy();
            !IGNORED.contains(&name_str.as_ref())
        })
        .collect();

    entries.sort_by(|a, b| {
        let a_dir = a.file_type().is_ok_and(|ft| ft.is_dir());
        let b_dir = b.file_type().is_ok_and(|ft| ft.is_dir());
        match (a_dir, b_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.file_name().cmp(&b.file_name()),
        }
    });

    for entry in entries {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let is_dir = entry.file_type().is_ok_and(|ft| ft.is_dir());
        let item_expanded = is_dir && expanded.contains(&path);
        items.push(crate::explorer::ExplorerItem {
            path: path.clone(),
            name,
            is_dir,
            depth,
            expanded: item_expanded,
        });
        if is_dir && expanded.contains(&path) {
            let mut children = scan_dir(&path, depth + 1, expanded);
            items.append(&mut children);
        }
    }
    items
}
