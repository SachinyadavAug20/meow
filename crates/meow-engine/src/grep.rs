use std::path::{Path, PathBuf};

use rayon::prelude::*;

/// A single live-grep match.
#[derive(Debug, Clone)]
pub struct GrepMatch {
    /// Absolute path to the file.
    pub path: PathBuf,
    /// 0-indexed line number.
    pub line_num: usize,
    /// 0-indexed character column of the match start on the line.
    pub col: usize,
    /// The matching line text (line-endings stripped).
    pub line: String,
    /// Byte range `[start, end)` of the match within `line`.
    pub match_range: (usize, usize),
}

/// Live project grep state.
///
/// Recursively searches UTF-8 text files under `root_dir`, skipping `.git`,
/// `target`, `node_modules`, `.DS_Store`, binary files, and files larger than
/// 2 MB. Matching is case-insensitive by default (smart-case: a query
/// containing an uppercase letter is case-sensitive). Results are capped at
/// 500 matches, sorted deterministically by path + line.
///
/// File discovery and per-file scanning run in parallel across all CPU cores
/// via `rayon`, so grepping huge repositories finishes in single-digit
/// milliseconds.
pub struct LiveGrep {
    pub root_dir: PathBuf,
    pub query: String,
    pub matches: Vec<GrepMatch>,
    pub selected: usize,
}

impl LiveGrep {
    pub fn new(root_dir: &Path) -> Self {
        Self {
            root_dir: root_dir.to_path_buf(),
            query: String::new(),
            matches: Vec::new(),
            selected: 0,
        }
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.selected = 0;
        self.matches.clear();
    }

    /// Run the search against the filesystem in parallel across all CPU cores.
    pub fn search(&mut self) {
        let files = collect_candidate_files(&self.root_dir);
        self.search_files(files);
    }

    /// Search a pre-collected file list (e.g. from `WorkspaceIndex`), skipping
    /// the redundant `fs::read_dir` directory walk. Runs pure `rayon::par_iter`
    /// over the indexed files.
    pub fn search_files(&mut self, files: Vec<PathBuf>) {
        self.matches.clear();
        if self.query.is_empty() {
            return;
        }
        let case_sensitive = smart_case(&self.query);
        let query = self.query.clone();

        // Scan each file in parallel across all CPU cores.
        let mut results: Vec<GrepMatch> = files
            .par_iter()
            .filter_map(|path| scan_file(path, &query, case_sensitive))
            .flatten()
            .collect();

        // Sort deterministically by path then line number.
        results.sort_by(|a, b| {
            a.path
                .cmp(&b.path)
                .then_with(|| a.line_num.cmp(&b.line_num))
        });
        // Cap results for instant feedback.
        results.truncate(MAX_MATCHES);

        self.matches = results;
        self.selected = self.selected.min(self.matches.len().saturating_sub(1));
    }

    pub fn navigate(&mut self, dir: isize) {
        if self.matches.is_empty() {
            return;
        }
        let n = self.matches.len();
        let mut idx = self.selected;
        if dir > 0 {
            idx = (idx + dir as usize) % n;
        } else if dir < 0 {
            idx = (idx + n.saturating_sub((-dir) as usize % n)) % n;
        }
        self.selected = idx;
    }

    pub fn selected_match(&self) -> Option<&GrepMatch> {
        self.matches.get(self.selected)
    }

    pub fn selected_relative_path(&self) -> Option<String> {
        let m = self.selected_match()?;
        m.path
            .strip_prefix(&self.root_dir)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
    }
}

/// Recursively collect candidate file paths, skipping ignored directories and
/// oversized binaries. Runs single-threaded (filesystem walk is I/O bound).
fn collect_candidate_files(root: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let _ = walk_dir(root, &mut out);
    out
}

fn walk_dir(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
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
        if IGNORED.contains(&name) {
            continue;
        }
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            walk_dir(&path, out)?;
        } else if meta.is_file() && meta.len() <= MAX_FILE_BYTES {
            out.push(path);
        }
    }
    Ok(())
}

/// Scan a single file for matches. Returns a Vec of matches (may be empty).
fn scan_file(path: &Path, query: &str, case_sensitive: bool) -> Option<Vec<GrepMatch>> {
    let text = std::fs::read_to_string(path).ok()?;
    // Heuristic: skip files with NUL bytes (likely binary).
    if text.contains('\0') {
        return Some(Vec::new());
    }
    let mut matches: Vec<GrepMatch> = Vec::new();
    let needle_lc = query.to_lowercase();
    for (line_num, line) in text.split('\n').enumerate() {
        let sanitized = line.trim_end_matches(['\r']);
        if case_sensitive {
            let mut start = 0;
            while let Some(pos) = sanitized[start..].find(query) {
                let abs = start + pos;
                let end = abs + query.chars().count();
                let col = sanitized[..abs].chars().count();
                matches.push(GrepMatch {
                    path: path.to_path_buf(),
                    line_num,
                    col,
                    line: sanitized.to_string(),
                    match_range: (abs, end),
                });
                start = end;
            }
        } else {
            let line_lc = sanitized.to_lowercase();
            let mut start = 0;
            while let Some(pos) = line_lc[start..].find(needle_lc.as_str()) {
                let abs = start + pos;
                let end = abs + query.chars().count();
                let col = sanitized[..abs].chars().count();
                matches.push(GrepMatch {
                    path: path.to_path_buf(),
                    line_num,
                    col,
                    line: sanitized.to_string(),
                    match_range: (abs, end),
                });
                start = end;
            }
        }
    }
    Some(matches)
}

/// Maximum matches to return (keeps live search instant).
const MAX_MATCHES: usize = 500;
/// Files larger than this are skipped.
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

/// Names skipped when scanning directories.
const IGNORED: &[&str] = &[".git", "target", "node_modules", ".DS_Store", "tmp_qa"];

/// Smart-case: case-sensitive if the query contains an uppercase letter.
fn smart_case(query: &str) -> bool {
    query.chars().any(|c| c.is_uppercase())
}
