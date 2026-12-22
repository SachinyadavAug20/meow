//! Filesystem listing and search operations.

use std::fs;
use std::path::{Path, PathBuf};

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
            entries.push(format!(
                "... ({} entries capped)",
                crate::tools::types::LIST_DIR_CAP
            ));
            break;
        }
    }

    entries.sort();
    Ok(entries)
}

/// Search the workspace for `query` (literal substring match). Returns up to
/// `SEARCH_MATCH_CAP` matches as `path:line:line_content`. Respects `.gitignore`.
pub fn search_workspace(executor: &ToolExecutor, query: String) -> ExecutorResult<Vec<String>> {
    let mut matches: Vec<String> = Vec::new();

    let gitignore = executor.root.root.join(".gitignore");
    let ignored = load_gitignore(&gitignore);

    let _ = walk_dir(
        &executor.root.root,
        &ignored,
        &query,
        &mut matches,
        crate::tools::types::SEARCH_MATCH_CAP,
    );

    Ok(matches)
}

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

fn is_ignored(path: &Path, ignored: &[String]) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    for pat in ignored {
        let pat = pat.trim_end_matches('/');
        if name == pat || path.to_string_lossy().contains(pat) {
            return true;
        }
    }
    false
}

fn walk_dir(
    dir: &Path,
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
            if !walk_dir(&path, ignored, query, matches, cap) {
                return false;
            }
        } else if metadata.is_file() {
            if metadata.len() > 2 * 1024 * 1024 {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                for (idx, line) in content.lines().enumerate() {
                    if line.contains(query) {
                        let rel = path
                            .strip_prefix(dir.parent().unwrap_or(Path::new("")))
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
