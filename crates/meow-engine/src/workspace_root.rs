//! Workspace root resolution.
//! Kept separate from `workspace.rs` to stay under the 300 LOC cap.

use crate::workspace::Workspace;
use std::path::{Path, PathBuf};

impl Workspace {
    /// Resolve the canonical workspace root from an optional CLI path.
    ///
    /// - `None` → the current working directory.
    /// - `Some(p)` → `p` made absolute relative to `cwd`, then canonicalized.
    ///   Directories are returned as-is; files (or non-existent paths) fall back
    ///   to their parent directory, or `cwd` when there is no usable parent.
    ///
    /// The result is always absolute and never an empty `OsStr`, so
    /// `fs::read_dir(root)` and `Path::parent()` on CLI filenames like
    /// `Cargo.toml` (whose parent is `""`) never silently fail.
    pub fn resolve_workspace_root(cli_path: Option<&Path>) -> PathBuf {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let Some(cli_path) = cli_path else {
            return cwd;
        };
        let abs = if cli_path.is_absolute() {
            cli_path.to_path_buf()
        } else {
            cwd.join(cli_path)
        };
        let resolved = std::fs::canonicalize(&abs).unwrap_or(abs);
        if resolved.is_dir() {
            return resolved;
        }
        // File (or non-existent) path: walk up from its parent directory looking
        // for a project marker (`.git` or `Cargo.toml`) so that opening a single
        // file like `meow crates/meow-ui/src/view.rs` resolves the real repo
        // root (`crates › meow-ui › src › view.rs` in the breadcrumb) rather
        // than just the file's immediate parent. Fall back to the file's parent
        // dir, then `cwd`, when no marker is found.
        let dir = match resolved.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
            _ => return cwd,
        };
        let mut cur = dir.clone();
        loop {
            if cur.join(".git").exists() || cur.join("Cargo.toml").exists() {
                return cur;
            }
            match cur.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => cur = parent.to_path_buf(),
                _ => break,
            }
        }
        dir
    }
}
