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
    /// `boundary` (when `Some`) stops the upward marker walk at that directory
    /// so a stray project marker outside the test fixture (e.g. `/tmp/Cargo.toml`)
    /// cannot hijack the result. Production callers pass `None` to walk all the
    /// way to the filesystem root.
    ///
    /// The result is always absolute and never an empty `OsStr`, so
    /// `fs::read_dir(root)` and `Path::parent()` on CLI filenames like
    /// `Cargo.toml` (whose parent is `""`) never silently fail.
    pub fn resolve_workspace_root(cli_path: Option<&Path>, boundary: Option<&Path>) -> PathBuf {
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
        // for a project marker. PASS 1: always find the true repository root by
        // walking all the way up looking for `.git` first. Only if NO `.git`
        // exists in any ancestor, fall back to the highest ancestor `Cargo.toml`
        // (workspace root), then the file's parent directory.
        let dir = match resolved.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
            _ => return cwd,
        };

        // Pass 1: find `.git` (true repository root).
        let mut cur = dir.clone();
        loop {
            if cur.join(".git").exists() {
                return cur;
            }
            if boundary.is_some_and(|b| cur == b) {
                break;
            }
            match cur.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => cur = parent.to_path_buf(),
                _ => break,
            }
        }

        // Pass 2: fall back to the deepest ancestor `Cargo.toml` (workspace
        // root). Walking up from `dir`, the first Cargo.toml we hit is the
        // deepest one.
        let mut cur = dir.clone();
        loop {
            if cur.join("Cargo.toml").exists() {
                return cur;
            }
            if boundary.is_some_and(|b| cur == b) {
                break;
            }
            match cur.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => cur = parent.to_path_buf(),
                _ => break,
            }
        }
        dir
    }

    /// Backwards-compatible wrapper that walks all the way to the filesystem
    /// root (no boundary). Used by production code such as `main.rs`.
    pub fn resolve_workspace_root_unbounded(cli_path: Option<&Path>) -> PathBuf {
        Self::resolve_workspace_root(cli_path, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_workspace_root_finds_git_first_over_nested_cargo_toml() {
        let root = std::env::temp_dir().join(format!("meow-root-test-{}", std::process::id()));
        std::fs::create_dir_all(root.join("crates/sub/src")).unwrap();
        // True repository root marker.
        std::fs::create_dir_all(root.join(".git")).unwrap();
        // Nested Cargo.toml that should NOT win over .git.
        std::fs::File::create(root.join("crates/sub/Cargo.toml")).unwrap();
        // File deep inside the nested crate.
        let deep_file = root.join("crates/sub/src/lib.rs");
        std::fs::File::create(&deep_file).unwrap();

        let result = Workspace::resolve_workspace_root_unbounded(Some(&deep_file));
        assert_eq!(result, root, "should resolve to the repo root (.git wins)");
    }

    #[test]
    fn resolve_workspace_root_falls_back_to_cargo_toml() {
        let root = std::env::temp_dir().join(format!("meow-cargo-test-{}", std::process::id()));
        std::fs::create_dir_all(root.join("crates/sub/src")).unwrap();
        // No .git anywhere; only a nested Cargo.toml.
        std::fs::File::create(root.join("crates/sub/Cargo.toml")).unwrap();
        let deep_file = root.join("crates/sub/src/lib.rs");
        std::fs::File::create(&deep_file).unwrap();

        // Boundary the walk at the test fixture root so a stray project marker
        // above it (e.g. /tmp/Cargo.toml) cannot hijack the result.
        let result = Workspace::resolve_workspace_root(Some(&deep_file), Some(&root));
        assert_eq!(
            result,
            root.join("crates/sub"),
            "should resolve to the deepest Cargo.toml ancestor within the boundary"
        );
    }

    #[test]
    fn resolve_workspace_root_directory_returns_as_is() {
        let root = std::env::temp_dir().join(format!("meow-dir-test-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let result = Workspace::resolve_workspace_root_unbounded(Some(&root));
        assert_eq!(result, root, "directory input returned as-is");
    }
}
