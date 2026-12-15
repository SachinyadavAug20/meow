use meow_engine::explorer::FileExplorer;
use std::fs;
use std::path::{Path, PathBuf};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("meow_explorer_test_{}", name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_file(root: &Path, rel: &str, contents: &str) -> PathBuf {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&path, contents).unwrap();
    path
}

#[test]
fn explorer_reveal_path_expands_ancestors_and_selects_file() {
    let root = temp_dir("reveal_nested");

    // Build a nested tree: crates/meow-ui/src/view.rs
    let deep = write_file(&root, "crates/meow-ui/src/view.rs", "fn main() {}");
    write_file(&root, "crates/meow-ui/lib.rs", "");
    write_file(&root, "crates/meow-core/src/buffer.rs", "");
    write_file(&root, "top_level.txt", "");

    let mut explorer = FileExplorer::new(&root);
    assert_eq!(explorer.selected, 0);
    assert!(!explorer.expanded.contains(&root.join("crates")));
    assert!(!explorer.expanded.contains(&root.join("crates/meow-ui")));
    assert!(!explorer.expanded.contains(&root.join("crates/meow-ui/src")));

    // Reveal the deep file: all ancestor dirs should expand and the file selected.
    explorer.reveal_path(&deep);

    assert!(explorer.expanded.contains(&root.join("crates")));
    assert!(explorer.expanded.contains(&root.join("crates/meow-ui")));
    assert!(explorer.expanded.contains(&root.join("crates/meow-ui/src")));

    let selected = explorer
        .items
        .get(explorer.selected)
        .expect("selected row exists");
    assert_eq!(selected.path, deep);
    assert_eq!(selected.name, "view.rs");
    assert!(!selected.is_dir);
}

#[test]
fn explorer_reveal_path_top_level_file_selects_without_expansion() {
    let root = temp_dir("reveal_toplevel");
    let top = write_file(&root, "top_level.txt", "hi");

    let mut explorer = FileExplorer::new(&root);
    explorer.reveal_path(&top);

    let selected = explorer
        .items
        .get(explorer.selected)
        .expect("selected row exists");
    assert_eq!(selected.path, top);
    assert_eq!(selected.name, "top_level.txt");
}

#[test]
fn explorer_reveal_path_outside_workspace_falls_back_to_zero() {
    let root = temp_dir("reveal_outside");
    write_file(&root, "a.txt", "");

    let mut explorer = FileExplorer::new(&root);
    // A path outside the workspace root should not panic and should fall back.
    let outside = std::env::temp_dir().join("does_not_exist_in_workspace.txt");
    explorer.reveal_path(&outside);

    // Should not panic; selection clamped to a valid index (0 here).
    assert!(explorer.selected < explorer.items.len());
}
