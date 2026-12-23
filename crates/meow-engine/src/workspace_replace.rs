//! Atomic workspace-wide search & replace engine.
//!
//! Pure `std` + `meow-core` — zero `gpui`/`tokio`/`rmpv`/`nvim`. Walks the
//! workspace tree skipping `.git`, `target`, `node_modules`, `.meow`, and
//! binary/oversized files, then applies replacements via temp-file + rename
//! in the same directory (atomic per file).

use std::path::{Path, PathBuf};

/// Preview of what a workspace replace would change.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReplacePreview {
    /// Total number of match occurrences across all files.
    pub total_matches: usize,
    /// Number of distinct files containing at least one match.
    pub files_matched: usize,
    /// Per-file match counts (only files with matches).
    pub per_file: Vec<(PathBuf, usize)>,
}

/// Directories skipped during workspace walk.
const SKIPPED_DIRS: &[&str] = &[".git", "target", "node_modules", ".meow"];
/// Files larger than this are treated as binary and skipped.
pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024; // 2 MB

/// Count literal occurrences of `needle` in every text file under `root`.
///
/// Skips non-UTF-8 / binary files and files over `MAX_FILE_BYTES`.
pub fn preview_workspace_replace(
    root: &Path,
    needle: &str,
    case_sensitive: bool,
) -> ReplacePreview {
    if needle.is_empty() {
        return ReplacePreview::default();
    }
    let mut files: Vec<PathBuf> = Vec::new();
    let _ = collect_files(root, &mut files);

    let needle_lc = if case_sensitive {
        None
    } else {
        Some(needle.to_lowercase())
    };
    let mut per_file: Vec<(PathBuf, usize)> = Vec::new();
    let mut total_matches = 0usize;
    let mut files_matched = 0usize;

    for path in files {
        let count = count_matches_in_file(&path, needle, needle_lc.as_deref(), case_sensitive);
        if count > 0 {
            per_file.push((path.clone(), count));
            total_matches += count;
            files_matched += 1;
        }
    }

    per_file.sort_by(|a, b| a.0.cmp(&b.0));
    ReplacePreview {
        total_matches,
        files_matched,
        per_file,
    }
}

/// Count literal (non-regex) occurrences of `needle` in a single file.
fn count_matches_in_file(
    path: &Path,
    needle: &str,
    needle_lc: Option<&str>,
    case_sensitive: bool,
) -> usize {
    let Ok(metadata) = std::fs::metadata(path) else {
        return 0;
    };
    if metadata.len() > MAX_FILE_BYTES {
        return 0;
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        return 0;
    };
    // Heuristic: skip files with NUL bytes (likely binary).
    if text.contains('\0') {
        return 0;
    }
    let mut count = 0usize;
    for line in text.split('\n') {
        let mut start = 0usize;
        if case_sensitive {
            while let Some(pos) = line[start..].find(needle) {
                count += 1;
                start += pos + needle.len();
            }
        } else {
            let line_lc = line.to_lowercase();
            let nl = needle_lc.unwrap_or(needle);
            while let Some(pos) = line_lc[start..].find(nl) {
                count += 1;
                start += pos + nl.len();
            }
        }
    }
    count
}

/// Recursively collect candidate file paths under `root`, skipping ignored
/// directories and oversized files.
fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let read_dir = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return Ok(()),
    };
    let mut entries: Vec<_> = read_dir.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };
        if SKIPPED_DIRS.contains(&name) {
            continue;
        }
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            collect_files(&path, out)?;
        } else if meta.is_file() && meta.len() <= MAX_FILE_BYTES {
            out.push(path);
        }
    }
    Ok(())
}
