//! Inline Git Blame: whole-file blame cached per `(file_path, buffer_version)`.
//! Pure `meow-engine` (zero `gpui`/`tokio`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Parsed blame for a single line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlameLine {
    pub commit: String,
    pub author: String,
    pub date: String,
    pub summary: String,
}

const UNCOMMITTED: &str = "0000000000000000000000000000000000000000";
const MAX_BLAME_FILES: usize = 8;

/// Per-file cached blame, keyed implicitly by path + buffer revision.
#[derive(Debug, Clone, Default)]
pub struct CachedBlame {
    pub lines: Vec<BlameLine>,
}

/// Bounded cache of whole-file blame results.
#[derive(Debug, Clone, Default)]
pub struct BlameCache {
    order: Vec<CacheKey>,
    entries: HashMap<CacheKey, CachedBlame>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    path: PathBuf,
    revision: usize,
}

impl BlameCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, path: &Path, revision: usize) -> Option<&Vec<BlameLine>> {
        let key = CacheKey {
            path: path.to_path_buf(),
            revision,
        };
        self.entries.get(&key).map(|c| &c.lines)
    }

    pub fn set(&mut self, path: &Path, revision: usize, lines: Vec<BlameLine>) {
        let key = CacheKey {
            path: path.to_path_buf(),
            revision,
        };
        if self.entries.contains_key(&key) {
            if let Some(pos) = self.order.iter().position(|k| k == &key) {
                self.order.remove(pos);
            }
            self.order.push(key.clone());
            self.entries.insert(key, CachedBlame { lines });
            return;
        }
        if self.entries.len() >= MAX_BLAME_FILES
            && let Some(oldest) = self.order.first().cloned()
        {
            self.order.remove(0);
            self.entries.remove(&oldest);
        }
        self.order.push(key.clone());
        self.entries.insert(key, CachedBlame { lines });
    }
}

/// Parse `git blame --line-porcelain -- <path>` whole-file output into per-line
/// `BlameLine`s.
pub fn parse_line_porcelain_blame(output: &str) -> Vec<BlameLine> {
    let mut result: Vec<BlameLine> = Vec::new();
    let mut current_block: Option<String> = None;
    for line in output.lines() {
        if line.len() == 40 && line.chars().all(|c| c.is_ascii_hexdigit()) {
            if let Some(block) = current_block.take() {
                result.push(parse_blame_block(&block));
            }
            current_block = Some(line.to_string());
        } else if let Some(block) = current_block.as_mut() {
            block.push('\n');
            block.push_str(line);
        }
    }
    if let Some(block) = current_block {
        result.push(parse_blame_block(&block));
    }
    result
}

fn parse_blame_block(block: &str) -> BlameLine {
    let mut commit = String::new();
    let mut author = String::new();
    let mut date = String::new();
    let mut summary = String::new();
    for line in block.lines() {
        if commit.is_empty() && line.len() == 40 && line.chars().all(|c| c.is_ascii_hexdigit()) {
            commit = line.to_string();
            continue;
        }
        if let Some(rest) = line.strip_prefix("author ") {
            author = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("author-time ") {
            let ts: i64 = rest.trim().parse().unwrap_or(0);
            date = format_relative_date(ts);
        } else if let Some(rest) = line.strip_prefix("summary ") {
            summary = rest.trim().to_string();
        } else if line.starts_with("filename ") {
            break;
        }
    }
    if commit.is_empty() {
        commit = UNCOMMITTED.to_string();
    }
    if author.is_empty() {
        author = "Unknown".to_string();
    }
    if summary.is_empty() {
        summary = "(no summary)".to_string();
    }
    BlameLine {
        commit,
        author,
        date,
        summary,
    }
}

/// Format a unix timestamp as a short relative date string.
fn format_relative_date(ts: i64) -> String {
    const DAY: i64 = 86400;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let age_days = (now - ts).div_euclid(DAY);
    if age_days <= 0 {
        "today".to_string()
    } else if age_days == 1 {
        "1d ago".to_string()
    } else if age_days < 7 {
        format!("{}d ago", age_days)
    } else if age_days < 30 {
        format!("{}w ago", age_days / 7)
    } else {
        format!("{}mo ago", age_days / 30)
    }
}

/// Run `git blame --line-porcelain` for the whole file in `root` and parse all
/// lines. Falls back to `--porcelain` when `--line-porcelain` is unsupported.
pub fn fetch_blame_file(root: &Path, rel_path: &str) -> Result<Vec<BlameLine>, String> {
    let mut lines = parse_line_porcelain_blame(&String::from_utf8_lossy(
        &run_blame(root, rel_path, true).stdout,
    ));
    if lines.is_empty() {
        lines = parse_line_porcelain_blame(&String::from_utf8_lossy(
            &run_blame(root, rel_path, false).stdout,
        ));
    }
    Ok(lines)
}

fn run_blame(root: &Path, rel_path: &str, line_porcelain: bool) -> std::process::Output {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("blame");
    if line_porcelain {
        cmd.arg("--line-porcelain");
    } else {
        cmd.arg("--porcelain");
    }
    cmd.args(["--", rel_path]).current_dir(root);
    cmd.output().unwrap_or_else(|_| std::process::Output {
        status: std::process::ExitStatus::default(),
        stdout: Vec::new(),
        stderr: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(commit: &str, author: &str, ts: i64, summary: &str) -> String {
        format!(
            "{commit}\nauthor {author}\nauthor-mail <{author}@example.com>\nauthor-time {ts} +0000\nauthor-tz +0000\nsummary {summary}\nfilename src/lib.rs\n content line\n"
        )
    }

    #[test]
    fn parse_line_porcelain_blame_multiple_lines() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let output = format!(
            "{}\n{}\n",
            block(
                "c93f6c1e8f6e3f8a2b3c4d5e6f7a8b9c0d1e2f3a",
                "Alice",
                now - 86400 * 3,
                "Fix the login flow"
            ),
            block(
                "0000000000000000000000000000000000000000",
                "Nobody",
                0,
                "Not committed yet"
            ),
        );
        let lines = parse_line_porcelain_blame(&output);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].author, "Alice");
        assert_eq!(lines[0].summary, "Fix the login flow");
        assert!(!lines[0].date.is_empty());
        assert!(lines[0].date.contains("ago"));
        assert_eq!(lines[1].author, "Nobody");
        assert_eq!(lines[1].summary, "Not committed yet");
        assert_eq!(lines[1].commit, UNCOMMITTED);
    }

    #[test]
    fn parse_line_porcelain_blame_empty() {
        assert!(parse_line_porcelain_blame("").is_empty());
    }

    #[test]
    fn blame_cache_evicts_oldest_when_full() {
        let mut cache = BlameCache::new();
        let p1 = std::path::Path::new("a.rs");
        let p2 = std::path::Path::new("b.rs");
        let p3 = std::path::Path::new("c.rs");
        let one = || {
            vec![BlameLine {
                commit: "a".repeat(40),
                author: "A".into(),
                date: "today".into(),
                summary: "s".into(),
            }]
        };
        cache.set(p1, 1, one());
        cache.set(p2, 1, one());
        cache.set(p3, 1, one());
        for i in 4..=9 {
            cache.set(std::path::Path::new(&format!("f{i}.rs")), 1, one());
        }
        assert!(cache.get(p1, 1).is_none());
        assert!(cache.get(p2, 1).is_some());
        assert!(cache.get(p3, 1).is_some());
    }

    #[test]
    fn blame_cache_invalidates_on_revision_bump() {
        let mut cache = BlameCache::new();
        let p = std::path::Path::new("a.rs");
        cache.set(p, 1, one_vec());
        assert!(cache.get(p, 1).is_some());
        assert!(cache.get(p, 2).is_none());
    }

    fn one_vec() -> Vec<BlameLine> {
        vec![BlameLine {
            commit: "a".repeat(40),
            author: "A".into(),
            date: "today".into(),
            summary: "s".into(),
        }]
    }
}
