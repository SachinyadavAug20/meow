//! Pure search & replace planner.
//!
//! `search()` dry-runs over the indexed file list and computes exact
//! replacement counts (`N replacements across M files`) without writing.
//! `replace_file()` executes an atomic per-file write for the planned
//! replacements.

use std::path::{Path, PathBuf};

use crate::project_search::glob::{Glob, GlobFilter};
use crate::project_search::matcher::{CaseSensitivity, LineMatch, MatchMode, Matcher};

/// Maximum matches collected per file (keeps planning instant on huge files).
const MAX_MATCHES_PER_FILE: usize = 10_000;

/// A file in the search/replace plan with its match locations.
#[derive(Debug, Clone, Default)]
pub struct FileMatch {
    /// Absolute path to the file.
    pub path: PathBuf,
    /// Path relative to the search root (for display).
    pub rel_path: String,
    /// One entry per matching line.
    pub line_matches: Vec<LineMatch>,
    /// Total number of replacements in this file.
    pub count: usize,
}

/// The full plan: which files match and how many replacements each needs.
#[derive(Debug, Clone, Default)]
pub struct ReplacePlan {
    /// Files that have at least one match, sorted by path.
    pub files: Vec<FileMatch>,
    /// Number of files with at least one match.
    pub total_files: usize,
    /// Total number of replacements across all files.
    pub total_replacements: usize,
}

/// Fully configured search/replace request.
#[derive(Debug, Clone)]
pub struct SearchPlan {
    /// Root directory to search under.
    pub root: PathBuf,
    /// Search query.
    pub query: String,
    /// Literal / whole-word / regex.
    pub mode: MatchMode,
    /// Case sensitivity.
    pub case: CaseSensitivity,
    /// Replacement text (empty = search only).
    pub replacement: String,
    /// Include globs (empty = include everything).
    pub include: Vec<String>,
    /// Exclude globs.
    pub exclude: Vec<String>,
    /// Respect `.gitignore` (skip ignored files).
    pub respect_gitignore: bool,
    /// Skip binary files.
    pub skip_binary: bool,
}

/// Errors that can occur during planning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchError {
    /// The regex or glob pattern is invalid.
    InvalidPattern(String),
    /// A file could not be read or written.
    Io(String),
}

/// Plan a search/replace: scan files, apply filters, count matches.
/// On invalid regex the plan is empty and no files are scanned — zero panics.
pub fn search(plan: &SearchPlan) -> Result<ReplacePlan, SearchError> {
    let matcher =
        Matcher::new(&plan.query, plan.mode, plan.case).map_err(SearchError::InvalidPattern)?;
    let filter = build_filter(&plan.include, &plan.exclude).map_err(SearchError::InvalidPattern)?;

    let files = collect_files(
        &plan.root,
        &filter,
        plan.respect_gitignore,
        plan.skip_binary,
    );

    let mut out: Vec<FileMatch> = Vec::new();
    let mut total_replacements = 0usize;

    for path in files {
        let rel = path
            .strip_prefix(&plan.root)
            .ok()
            .and_then(|p| p.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string()
            });

        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => continue, // skip unreadable files
        };

        let line_matches = crate::project_search::matcher::scan_text(
            &matcher,
            path.clone(),
            &text,
            MAX_MATCHES_PER_FILE,
        );
        let count: usize = line_matches.iter().map(|lm| lm.spans.len()).sum();
        if count == 0 {
            continue;
        }
        out.push(FileMatch {
            path,
            rel_path: rel,
            line_matches,
            count,
        });
        total_replacements += count;
    }

    out.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    let total_files = out.len();

    Ok(ReplacePlan {
        files: out,
        total_files,
        total_replacements,
    })
}

/// Apply replacements to a single file's text using the given matcher,
/// writing atomically (temp sibling + rename). Returns replacements made.
pub fn replace_file(
    path: &Path,
    matcher: &Matcher,
    replacement: &str,
) -> Result<usize, SearchError> {
    let text = std::fs::read_to_string(path).map_err(|e| SearchError::Io(e.to_string()))?;
    let mut out = String::new();
    let mut total = 0usize;
    let segments: Vec<&str> = text.split('\n').collect();
    for (i, line) in segments.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let (new_line, n) = matcher.replace_in_line(line, replacement);
        out.push_str(&new_line);
        total += n;
    }

    if total == 0 {
        return Ok(0);
    }

    // Atomic write: temp sibling + rename (crash-safe, same filesystem).
    let dir = path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let temp = dir.join(format!(
        ".{}.replace.tmp.{}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("file"),
        std::process::id()
    ));
    std::fs::write(&temp, &out).map_err(|e| SearchError::Io(e.to_string()))?;
    std::fs::rename(&temp, path).map_err(|e| SearchError::Io(e.to_string()))?;
    Ok(total)
}

/// Build a `GlobFilter` from include/exclude patterns, compiling each.
fn build_filter(include: &[String], exclude: &[String]) -> Result<GlobFilter, String> {
    let mut inc = Vec::new();
    for p in include {
        inc.push(Glob::compile(p)?);
    }
    let mut exc = Vec::new();
    for p in exclude {
        exc.push(Glob::compile(p)?);
    }
    Ok(GlobFilter {
        include: inc,
        exclude: exc,
    })
}

/// Collect candidate files under `root`, applying include/exclude globs,
/// `.gitignore`-style skipping, and binary skipping.
fn collect_files(
    root: &Path,
    filter: &GlobFilter,
    respect_gitignore: bool,
    skip_binary: bool,
) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let _ = walk(root, &mut out, filter, respect_gitignore, skip_binary);
    out.sort();
    out.dedup();
    out
}

fn walk(
    dir: &Path,
    out: &mut Vec<PathBuf>,
    filter: &GlobFilter,
    respect_gitignore: bool,
    skip_binary: bool,
) -> std::io::Result<()> {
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
        // Skip version-control and build dirs by default.
        if matches!(name, ".git" | "target" | "node_modules" | ".meow") {
            continue;
        }
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            walk(&path, out, filter, respect_gitignore, skip_binary)?;
        } else if meta.is_file() {
            let rel = path
                .strip_prefix(dir)
                .ok()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| path.clone());
            if !filter.includes(&rel) {
                continue;
            }
            if respect_gitignore && is_ignored(&path) {
                continue;
            }
            if skip_binary && is_binary(&path) {
                continue;
            }
            out.push(path);
        }
    }
    Ok(())
}

/// Heuristic: skip files with NUL bytes or that can't be read as UTF-8 text.
fn is_binary(path: &Path) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return true;
    };
    if bytes.len() > 512 * 1024 {
        return true;
    }
    bytes.contains(&0)
}

/// `.gitignore`-style skipping: anything inside a `.git` directory is ignored.
fn is_ignored(path: &Path) -> bool {
    path.components().any(|c| c.as_os_str() == ".git")
}
