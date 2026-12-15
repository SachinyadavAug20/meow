use crate::explorer::ExplorerItem;
use crate::workspace::FileEntry;

/// Flatten a recursive `FileEntry` tree into depth-first `ExplorerItem`s.
pub fn flatten_file_tree(entries: &[FileEntry]) -> Vec<ExplorerItem> {
    let mut items = Vec::new();
    flatten_entry(entries, 0, &mut items);
    items
}

fn flatten_entry(entries: &[FileEntry], depth: usize, out: &mut Vec<ExplorerItem>) {
    for entry in entries {
        out.push(ExplorerItem {
            path: entry.path.clone(),
            name: entry.name.clone(),
            is_dir: entry.is_dir,
            depth,
            expanded: false,
        });
        if entry.is_dir {
            flatten_entry(&entry.children, depth + 1, out);
        }
    }
}
