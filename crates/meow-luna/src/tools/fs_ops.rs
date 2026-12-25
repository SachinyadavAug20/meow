//! Filesystem listing and search operations.

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::tools::types::{ExecutorError, ExecutorResult, ToolExecutor};

/// List directory entries within the workspace. Returns sorted entry names
/// with a type marker (`[d]` for dir, `[f]` for file). Capped at
/// `LIST_DIR_CAP` entries. Respects `.gitignore`.
pub fn list_dir(executor: &ToolExecutor, path: PathBuf) -> ExecutorResult<Vec<String>> {
    let canonical = executor.root.canonicalize_and_guard(&path)?;

    let metadata = fs::metadata(&canonical).map_err(|e| ExecutorError::Io {
        path: canonical.to_string_lossy().to_string(),
        reason: e.to_string(),
    })?;
    if !metadata.is_dir() {
        return Err(ExecutorError::NotFound {
            path: canonical.to_string_lossy().to_string(),
        });
    }

    let gitignore = executor.root.root.join(".gitignore");
    let ignored = load_gitignore(&gitignore);

    let mut entries: Vec<String> = Vec::new();
    let mut capped = false;
    for entry in fs::read_dir(&canonical).map_err(|e| ExecutorError::Io {
        path: canonical.to_string_lossy().to_string(),
        reason: e.to_string(),
    })? {
        let entry = entry.map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy().to_string();

        if name_str == ".git" {
            continue;
        }
        let full = canonical.join(&name);
        if is_ignored(&full, &ignored) {
            continue;
        }

        let marker = if entry
            .file_type()
            .map_err(|e| ExecutorError::Io {
                path: canonical.to_string_lossy().to_string(),
                reason: e.to_string(),
            })?
            .is_dir()
        {
            "[d]"
        } else {
            "[f]"
        };
        entries.push(format!("{marker} {name_str}"));

        if entries.len() >= crate::tools::types::LIST_DIR_CAP {
            capped = true;
            break;
        }
    }

    entries.sort();
    // Append the cap notice *after* sorting so it sorts to the end instead of
    // being interleaved alphabetically with the real entries.
    if capped {
        entries.push(format!(
            "... ({} entries capped)",
            crate::tools::types::LIST_DIR_CAP
        ));
    }

    Ok(entries)
}

/// Search the workspace for `query` (literal substring match). Returns up to
/// `SEARCH_MATCH_CAP` matches as `path:line:line_content`. Respects `.gitignore`.
///
/// Match paths are reported relative to the workspace root (`root`), so they
/// can be passed directly to `read_file`.
pub fn search_workspace(executor: &ToolExecutor, query: String) -> ExecutorResult<Vec<String>> {
    let mut matches: Vec<String> = Vec::new();
    let root = executor.root.root.clone();

    let gitignore = root.join(".gitignore");
    let ignored = load_gitignore(&gitignore);

    let _ = walk_dir(
        &root,
        &root,
        &ignored,
        &query,
        &mut matches,
        crate::tools::types::SEARCH_MATCH_CAP,
    );

    Ok(matches)
}

/// Directories always ignored by component name, regardless of `.gitignore`.
const DEFAULT_IGNORE_DIRS: &[&str] = &[
    "target",
    "node_modules",
    ".git",
    "dist",
    "build",
    "__pycache__",
];

fn load_gitignore(path: &Path) -> Vec<String> {
    let mut patterns = Vec::new();
    if let Ok(content) = fs::read_to_string(path) {
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            patterns.push(line.to_string());
        }
    }
    patterns
}

/// Return `true` if `path` should be ignored.
///
/// Default build/output directories are always ignored by component name.
/// `.gitignore` entries are matched against path components (basename match for
/// patternless patterns, suffix/segment match for patterns containing `/`)
/// rather than raw substring `.contains()`, which previously hid files like
/// `layout.rs` and `router.rs` when `.gitignore` contained `out`.
fn is_ignored(path: &Path, ignored: &[String]) -> bool {
    if is_default_ignored(path) {
        return true;
    }
    let path_str = path.to_string_lossy();
    for pat in ignored {
        let pat = pat.trim_end_matches('/');
        if pat.is_empty() {
            continue;
        }
        if pattern_matches(path, &path_str, pat) {
            return true;
        }
    }
    false
}

fn is_default_ignored(path: &Path) -> bool {
    path.components().any(|c| match c {
        Component::Normal(name) => DEFAULT_IGNORE_DIRS
            .iter()
            .any(|&d| name.to_string_lossy() == d),
        _ => false,
    })
}

/// Match a single `.gitignore` pattern against `path`.
///
/// Patterns without `/` are matched against any path component (basename
/// match). Patterns containing `/` are matched as a path suffix or segment.
fn pattern_matches(path: &Path, path_str: &str, pat: &str) -> bool {
    if pat.contains('/') {
        // Path-anchored pattern: match the full path, a path suffix, or a
        // path segment.
        path_str == pat
            || path_str.ends_with(pat)
            || path_str.contains(&format!("/{pat}"))
            || path_str.ends_with(&format!("/{pat}"))
    } else {
        // Basename/component match: the pattern matches a single directory or
        // file name component anywhere in the path.
        path.components().any(|c| match c {
            Component::Normal(name) => name.to_string_lossy() == pat,
            _ => false,
        }) || path_str == pat
            || path_str.contains(&format!("/{pat}"))
            || path_str.ends_with(&format!("/{pat}"))
    }
}

fn walk_dir(
    dir: &Path,
    root: &Path,
    ignored: &[String],
    query: &str,
    matches: &mut Vec<String>,
    cap: usize,
) -> bool {
    if matches.len() >= cap {
        return false;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return true;
    };
    for entry in entries.flatten() {
        if matches.len() >= cap {
            return false;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" {
            continue;
        }
        if is_ignored(&path, ignored) {
            continue;
        }
        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if metadata.is_dir() {
            if !walk_dir(&path, root, ignored, query, matches, cap) {
                return false;
            }
        } else if metadata.is_file() {
            if metadata.len() > 2 * 1024 * 1024 {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                for (idx, line) in content.lines().enumerate() {
                    if line.contains(query) {
                        // Report paths relative to the workspace root so they
                        // can be passed directly to `read_file`.
                        let rel = path
                            .strip_prefix(root)
                            .unwrap_or(&path)
                            .to_string_lossy()
                            .to_string();
                        matches.push(format!("{rel}:{}:{}", idx + 1, line));
                        if matches.len() >= cap {
                            return false;
                        }
                    }
                }
            }
        }
    }
    true
}
