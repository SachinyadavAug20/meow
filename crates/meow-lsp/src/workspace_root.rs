//! Workspace-root resolution for the LSP client.

use std::path::{Path, PathBuf};

/// Find the workspace root for `file_path` by walking up from its parent
/// directory looking for any of `markers`. `boundary` (when `Some`) stops the
/// walk at that directory so a stray marker outside the fixture cannot hijack
/// the result; production callers pass `None` to walk to the filesystem root.
pub fn find_workspace_root(file_path: &Path, markers: &[&str], boundary: Option<&Path>) -> PathBuf {
    let abs = absolutize_path(file_path);
    let mut dir = abs.parent().unwrap_or(Path::new("")).to_path_buf();
    let mut seen = std::collections::HashSet::new();
    loop {
        if !seen.insert(dir.clone()) {
            break;
        }
        if markers.iter().any(|m| dir.join(m).exists()) {
            return dir;
        }
        if boundary.is_some_and(|b| dir == b) {
            break;
        }
        if !dir.pop() {
            break;
        }
    }
    abs.parent().unwrap_or(Path::new("")).to_path_buf()
}

/// Resolve a potentially relative path into an absolute path.
pub(crate) fn absolutize_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    if let Ok(canon) = path.canonicalize() {
        return canon;
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(path))
        .unwrap_or_else(|_| path.to_path_buf())
}
