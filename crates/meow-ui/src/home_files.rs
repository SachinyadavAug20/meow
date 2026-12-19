use meow_engine::workspace::Workspace;
use std::path::PathBuf;

// True if `path` is a transient image artifact that should be de-prioritized.
fn is_image_artifact(path: &std::path::Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg"
    )
}

// Returns `true` if `path` is a real source/markdown/config file worth surfacing on the Home Screen.
fn is_source_file(path: &std::path::Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "rs" | "toml"
            | "md"
            | "markdown"
            | "json"
            | "yaml"
            | "yml"
            | "go"
            | "py"
            | "ts"
            | "tsx"
            | "js"
            | "jsx"
            | "c"
            | "h"
            | "cpp"
            | "hpp"
            | "lock"
            | "txt"
            | "gitignore"
    )
}

/// Canonicalize a path for deduplication: resolves `..`, symlinks, and
/// relative components so that the same file referenced by different path
/// strings is recognized as a single entry. Falls back to the path itself if
/// canonicalization fails (e.g. file doesn't yet exist on disk).
fn canonicalized(path: &std::path::Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Single source of truth: MRU recent files first, then workspace files sorted,
/// deduplicated, capped at 8 entries. Image artifacts are de-prioritized.
pub fn home_file_entries(workspace: &Workspace, recent: &[PathBuf]) -> Vec<PathBuf> {
    let mut workspace_files: Vec<PathBuf> =
        workspace.file_tree.iter().flat_map(collect_files).collect();
    workspace_files.sort();
    // Filter out recent entries that no longer exist on disk as a regular
    // file. Resolve relative paths against `root_dir` before checking
    // `.is_file()` (workspace, not `cwd`). Using `.is_file()` (not just
    // `.exists()`) ensures directories, broken symlinks, and other non-file
    // entries can never appear as phantom recent files.
    let recent: Vec<PathBuf> = recent
        .iter()
        .filter(|p| {
            let resolved = if p.is_relative() {
                workspace
                    .root_dir
                    .as_deref()
                    .map(|root| root.join(p))
                    .unwrap_or_else(|| p.to_path_buf())
            } else {
                p.to_path_buf()
            };
            if !resolved.is_file() {
                return false;
            }
            // When a workspace root is set, only surface files that live inside
            // it (canonicalized `starts_with`), preventing stale or
            // outside-workspace entries (e.g. a phantom `AGENT.md`) from
            // appearing alongside `AGENTS.md`. Falls back to a direct
            // `starts_with` if canonicalization fails (root not on disk yet).
            if let Some(root) = workspace.root_dir.as_deref() {
                let inside_root = match (root.canonicalize(), resolved.canonicalize()) {
                    (Ok(canon_root), Ok(canon_resolved)) => canon_resolved.starts_with(&canon_root),
                    _ => resolved.starts_with(root),
                };
                if !inside_root {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();
    let mut entries: Vec<PathBuf> = Vec::with_capacity(8);
    let mut seen: Vec<PathBuf> = Vec::with_capacity(8);
    let mark_seen = |entries: &mut Vec<PathBuf>, seen: &mut Vec<PathBuf>, path: &PathBuf| {
        entries.push(path.clone());
        seen.push(canonicalized(path));
    };
    let is_seen = |seen: &[PathBuf], path: &PathBuf| {
        let canon = canonicalized(path);
        seen.contains(&canon)
    };

    // First pass: source/markdown/config files (real project files).
    for path in recent.iter().chain(workspace_files.iter()) {
        if entries.len() == 8 {
            break;
        }
        if !is_seen(&seen, path) && is_source_file(path) {
            mark_seen(&mut entries, &mut seen, path);
        }
    }
    // Second pass: image artifacts and misc files.
    for path in recent.iter().chain(workspace_files.iter()) {
        if entries.len() == 8 {
            break;
        }
        if !is_seen(&seen, path) && is_image_artifact(path) {
            mark_seen(&mut entries, &mut seen, path);
        }
    }
    // Third pass: anything still not added (non-source, non-image files).
    for path in recent.iter().chain(workspace_files.iter()) {
        if entries.len() == 8 {
            break;
        }
        if !is_seen(&seen, path) {
            mark_seen(&mut entries, &mut seen, path);
        }
    }
    entries
}

/// Map a Home Screen digit key ('1'..'8') to a zero-based row index.
pub(crate) fn home_digit_index(ch: char) -> Option<usize> {
    let digit = ch.to_digit(10)? as usize;
    if (1..=8).contains(&digit) {
        Some(digit - 1)
    } else {
        None
    }
}

/// Collect all file paths under a file tree entry (recursive).
pub(crate) fn collect_files(entry: &meow_engine::workspace::FileEntry) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if !entry.is_dir {
        out.push(entry.path.clone());
    }
    for child in &entry.children {
        out.extend(collect_files(child));
    }
    out
}

/// Re-export card rendering for use by `view_home.rs` and `home_screen.rs`.
pub use crate::home_files_card::{mru_row, recent_files_card};
