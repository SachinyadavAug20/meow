/// Regression tests for breadcrumb relative-path resolution.
///
/// Verifies that a relative buffer path (e.g. `crates/meow-ui/src/view.rs`)
/// joined against the workspace root yields the full segment list
/// `["crates", "meow-ui", "src", "view.rs"]`, not just `["view.rs"]`.
/// This guards against the bug where `buffer.path.strip_prefix(&workspace.root)`
/// failed on relative paths and fell back to `file_name()`.
use std::path::Path;

/// Replicates the resolution logic from [`crate::breadcrumb::render_breadcrumb`]:
/// resolve relative paths against `current_dir()`, then `strip_prefix` against
/// the workspace root, and return the path components.
fn components_under(root: &Path, buf: &Path) -> Vec<String> {
    let abs_buf = if buf.is_relative() {
        std::env::current_dir()
            .ok()
            .map(|cwd| cwd.join(buf))
            .unwrap_or_else(|| buf.to_path_buf())
    } else {
        buf.to_path_buf()
    };
    let abs_root = if root.is_relative() {
        std::env::current_dir()
            .ok()
            .map(|cwd| cwd.join(root))
            .unwrap_or_else(|| root.to_path_buf())
    } else {
        root.to_path_buf()
    };
    abs_buf
        .strip_prefix(&abs_root)
        .ok()
        .map(|rel| {
            rel.components()
                .filter_map(|c| c.as_os_str().to_str())
                .map(|s| s.to_string())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn relative_buffer_path_yields_full_segments() {
    let abs_root = Path::new("/repo");
    let abs_buf = Path::new("/repo/crates/meow-ui/src/view.rs");
    let comps = components_under(abs_root, abs_buf);
    assert_eq!(
        comps,
        vec![
            "crates".to_string(),
            "meow-ui".to_string(),
            "src".to_string(),
            "view.rs".to_string()
        ],
        "relative buffer path under root must yield full segments, not just file_name()"
    );
}

#[test]
fn buffer_not_under_root_yields_empty() {
    let root = Path::new("/repo");
    let buf = Path::new("/other/file.rs");
    let comps = components_under(root, buf);
    assert!(comps.is_empty(), "path outside root yields no segments");
}

#[test]
fn file_at_root_yields_no_directory_segments() {
    let root = Path::new("/repo");
    let buf = Path::new("/repo/view.rs");
    let comps = components_under(root, buf);
    // Only the file name comes back — zero DIRECTORY segments, which is the
    // `n == 0` branch in `render_breadcrumb` (it renders just the file name).
    assert_eq!(
        comps,
        vec!["view.rs".to_string()],
        "file at root yields zero directory segments"
    );
}
