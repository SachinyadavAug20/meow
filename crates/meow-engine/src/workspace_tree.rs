//! File tree scanning for `Workspace`.

use crate::config::MEOW_DIR;
use crate::ignore::IgnoreFilter;
use crate::workspace::FileEntry;
use crate::workspace_index::WorkspaceIndex;
use std::path::Path;

/// Build the file tree from the workspace root dir.
pub fn build_file_tree(root_dir: Option<&std::path::Path>) -> (Vec<FileEntry>, WorkspaceIndex) {
    let root = match root_dir {
        Some(r) => r.to_path_buf(),
        None => return (Vec::new(), WorkspaceIndex::new()),
    };
    let ignore = IgnoreFilter::load(&root.join(MEOW_DIR).join("ignore"));
    let file_tree = scan_dir(&root, &ignore);
    let index = WorkspaceIndex::build_index(&root);
    (file_tree, index)
}

/// Recursively scan a directory into `FileEntry`s, skipping ignored paths.
fn scan_dir(dir: &Path, ignore: &IgnoreFilter) -> Vec<FileEntry> {
    let mut entries: Vec<FileEntry> = Vec::new();
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return entries;
    };
    let mut items: Vec<_> = read_dir
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name();
            let name_str = name.to_string_lossy();
            !matches!(
                name_str.as_ref(),
                ".git" | "target" | "node_modules" | ".DS_Store" | "tmp_qa"
            ) && !ignore.is_ignored(&e.path())
        })
        .collect();
    items.sort_by(|a, b| {
        let a_is_dir = a.file_type().is_ok_and(|ft| ft.is_dir());
        let b_is_dir = b.file_type().is_ok_and(|ft| ft.is_dir());
        match (a_is_dir, b_is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.file_name().cmp(&b.file_name()),
        }
    });
    for item in items {
        let path = item.path();
        let mut entry = FileEntry::new(path.clone());
        if entry.is_dir {
            entry.children = scan_dir(&path, ignore);
        }
        entries.push(entry);
    }
    entries
}

/// Flatten a `FileEntry` tree into a depth-ordered `Vec<ExplorerItem>`.
pub fn flatten_file_tree(tree: &[FileEntry]) -> Vec<crate::explorer::ExplorerItem> {
    let mut out: Vec<crate::explorer::ExplorerItem> = Vec::new();
    for entry in tree {
        out.push(crate::explorer::ExplorerItem {
            path: entry.path.clone(),
            name: entry.name.clone(),
            is_dir: entry.is_dir,
            depth: 0,
            expanded: entry.open,
        });
        if entry.is_dir {
            let mut children = flatten_file_tree(&entry.children);
            for child in &mut children {
                child.depth += 1;
            }
            out.extend(children);
        }
    }
    out
}
