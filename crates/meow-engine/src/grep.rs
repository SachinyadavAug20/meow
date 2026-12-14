use std::path::{Path, PathBuf};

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
/// 200 matches for instant feedback.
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

    /// Run the search against the filesystem.
    pub fn search(&mut self) {
        self.matches.clear();
        if self.query.is_empty() {
            return;
        }
        let mut matches: Vec<GrepMatch> = Vec::new();
        let _ = self.walk(&self.root_dir, &mut matches);
        self.matches = matches;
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

    /// Relative path of the selected match, for display.
    pub fn selected_relative_path(&self) -> Option<String> {
        let m = self.selected_match()?;
        m.path
            .strip_prefix(&self.root_dir)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
    }

    fn walk(&self, dir: &Path, matches: &mut Vec<GrepMatch>) -> std::io::Result<()> {
        if matches.len() >= MAX_MATCHES {
            return Ok(());
        }
        let Ok(read_dir) = std::fs::read_dir(dir) else {
            return Ok(());
        };
        let mut entries: Vec<_> = read_dir.filter_map(|e| e.ok()).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            if matches.len() >= MAX_MATCHES {
                break;
            }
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
                self.walk(&path, matches)?;
            } else if meta.is_file() {
                self.scan_file(&path, matches);
            }
        }
        Ok(())
    }

    fn scan_file(&self, path: &Path, matches: &mut Vec<GrepMatch>) {
        if matches.len() >= MAX_MATCHES {
            return;
        }
        // Skip oversized files (> 2 MB).
        let Ok(meta) = std::fs::metadata(path) else {
            return;
        };
        if meta.len() > MAX_FILE_BYTES {
            return;
        }
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        // Heuristic: skip files with NUL bytes (likely binary).
        if text.contains('\0') {
            return;
        }
        let case_sensitive = smart_case(&self.query);
        for (line_num, line) in text.split('\n').enumerate() {
            if matches.len() >= MAX_MATCHES {
                break;
            }
            let sanitized = line.trim_end_matches(['\r']);
            if case_sensitive {
                let mut start = 0;
                while let Some(pos) = sanitized[start..].find(self.query.as_str()) {
                    let abs = start + pos;
                    let end = abs + self.query.chars().count();
                    let col = sanitized[..abs].chars().count();
                    matches.push(GrepMatch {
                        path: path.to_path_buf(),
                        line_num,
                        col,
                        line: sanitized.to_string(),
                        match_range: (abs, end),
                    });
                    start = end;
                    if matches.len() >= MAX_MATCHES {
                        break;
                    }
                }
            } else {
                let needle_lc = self.query.to_lowercase();
                let line_lc = sanitized.to_lowercase();
                let mut start = 0;
                while let Some(pos) = line_lc[start..].find(needle_lc.as_str()) {
                    let abs = start + pos;
                    let end = abs + self.query.chars().count();
                    let col = sanitized[..abs].chars().count();
                    matches.push(GrepMatch {
                        path: path.to_path_buf(),
                        line_num,
                        col,
                        line: sanitized.to_string(),
                        match_range: (abs, end),
                    });
                    start = end;
                    if matches.len() >= MAX_MATCHES {
                        break;
                    }
                }
            }
        }
    }
}

/// Maximum matches to return (keeps live search instant).
const MAX_MATCHES: usize = 200;
/// Files larger than this are skipped.
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

/// Names skipped when scanning directories.
const IGNORED: &[&str] = &[".git", "target", "node_modules", ".DS_Store"];

/// Smart-case: case-sensitive if the query contains an uppercase letter.
fn smart_case(query: &str) -> bool {
    query.chars().any(|c| c.is_uppercase())
}
