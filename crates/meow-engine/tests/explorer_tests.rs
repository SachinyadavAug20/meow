use meow_engine::explorer::{ExplorerAction, FileExplorer, scroll_into_view};
use meow_engine::workspace::Workspace;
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

#[test]
fn explorer_scroll_into_view_moves_down_past_viewport_bottom() {
    // 10 items, 5 visible starting at 0; selecting index 5 (first invisible)
    // scrolls so it becomes the last visible row.
    assert_eq!(scroll_into_view(5, 0, 5, 10), 1);
    assert_eq!(scroll_into_view(9, 0, 5, 10), 5);
}

#[test]
fn explorer_scroll_into_view_moves_up_past_viewport_top() {
    // 10 items, 5 visible starting at 5; selecting index 0 scrolls back to top.
    assert_eq!(scroll_into_view(0, 5, 5, 10), 0);
    assert_eq!(scroll_into_view(3, 5, 5, 10), 3);
}

#[test]
fn explorer_scroll_into_view_already_visible_stays_put() {
    assert_eq!(scroll_into_view(2, 0, 5, 10), 0);
    assert_eq!(scroll_into_view(4, 1, 5, 10), 1);
}

#[test]
fn explorer_scroll_into_view_clamps_to_last_item_on_collapse() {
    // Tree shrank to 3 items; selection 100 clamps to the last row (2) which
    // is already visible at scroll_top 0.
    assert_eq!(scroll_into_view(100, 0, 5, 3), 0);
}

#[test]
fn explorer_scroll_into_view_empty_tree_stays_at_zero() {
    assert_eq!(scroll_into_view(0, 0, 5, 0), 0);
    assert_eq!(scroll_into_view(5, 10, 5, 0), 0);
}

#[test]
fn explorer_scroll_into_view_single_item_never_scrolls() {
    assert_eq!(scroll_into_view(0, 0, 5, 1), 0);
    assert_eq!(scroll_into_view(0, 100, 5, 1), 0);
}

#[test]
fn explorer_prompt_create_rejects_path_traversal() {
    let root = temp_dir("traversal_create");
    write_file(&root, "existing.txt", "hello");

    let mut explorer = FileExplorer::new(&root);
    let mut ws = Workspace::new();
    ws.root_dir = Some(root.clone());

    explorer.start_prompt(ExplorerAction::Create);
    for c in "../../etc/passwd".chars() {
        explorer.prompt_char(c);
    }
    let result = explorer.prompt_confirm(&mut ws);
    assert!(result.is_none());
    // No file created outside the workspace (temp_dir/etc/passwd doesn't exist).
    assert!(!std::env::temp_dir().join("etc/passwd").exists());
}

#[test]
fn explorer_prompt_create_rejects_nul_byte() {
    let root = temp_dir("nul_create");
    write_file(&root, "existing.txt", "hello");

    let mut explorer = FileExplorer::new(&root);
    let mut ws = Workspace::new();
    ws.root_dir = Some(root.clone());

    explorer.start_prompt(ExplorerAction::Create);
    for c in "bad\0name.txt".chars() {
        explorer.prompt_char(c);
    }
    let result = explorer.prompt_confirm(&mut ws);
    assert!(result.is_none());
    assert!(!root.join("badname.txt").exists());
    assert!(!root.join("bad\0name.txt").exists());
}

#[test]
fn explorer_prompt_create_rejects_empty_name() {
    let root = temp_dir("empty_create");
    write_file(&root, "existing.txt", "hello");

    let mut explorer = FileExplorer::new(&root);
    let mut ws = Workspace::new();
    ws.root_dir = Some(root.clone());

    explorer.start_prompt(ExplorerAction::Create);
    // Only whitespace — trim() makes it empty.
    for c in "   ".chars() {
        explorer.prompt_char(c);
    }
    let result = explorer.prompt_confirm(&mut ws);
    assert!(result.is_none());
}

#[test]
fn explorer_prompt_rename_rejects_path_traversal() {
    let root = temp_dir("traversal_rename");
    write_file(&root, "existing.txt", "hello");

    let mut explorer = FileExplorer::new(&root);
    // Select index 0 — should be the existing file or directory entry.
    // Rename needs a selected item; the first item at index 0 depends on scan
    // order. Just verify that a traversal name is rejected regardless.
    let mut ws = Workspace::new();
    ws.root_dir = Some(root.clone());

    explorer.start_prompt(ExplorerAction::Rename);
    for c in "../../outside.txt".chars() {
        explorer.prompt_char(c);
    }
    let result = explorer.prompt_confirm(&mut ws);
    assert!(result.is_none());
    assert!(!std::env::temp_dir().join("outside.txt").exists());
}
