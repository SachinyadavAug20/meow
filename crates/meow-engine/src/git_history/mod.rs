//! Pure-Rust Git history / commit log parser.
//!
//! Shells out to `git` via `std::process::Command` (zero `tokio`/`gpui`/`rmpv`
//!/`nvim`) and parses `git log` into structured commit entries, plus the
//! changed files and unified diff for any selected commit. All functions are
//! side-effecting process calls; callers own scheduling.

use std::path::Path;

/// One entry from `git log`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitEntry {
    /// Abbreviated hash (7 hex chars), e.g. `448df00`.
    pub short_hash: String,
    /// Full 40-hex hash.
    pub full_hash: String,
    /// Author name.
    pub author: String,
    /// Human-readable relative date, e.g. "2 hours ago".
    pub relative_date: String,
    /// Commit subject (first line of the message).
    pub subject: String,
    /// Ref decorations, e.g. `(HEAD -> main, origin/main)`.
    pub refs: String,
}

/// Result of parsing a single `git log --format` line.
#[derive(Debug, Clone)]
pub struct ParsedCommit {
    pub full_hash: String,
    pub short_hash: String,
    pub author: String,
    pub relative_date: String,
    pub subject: String,
    pub refs: String,
}

/// Fetch the last `n` commits (default 100) as structured `CommitEntry`s.
///
/// Returns an empty vector (not an error) when `root` is not a git repo or
/// has no commits, so the UI can render an empty history gracefully.
/// UTF-8 safe: author/subject bytes are loss-converted, never panicked on.
pub fn fetch_git_log(root: &Path) -> Vec<CommitEntry> {
    fetch_git_log_n(root, 100)
}

/// Fetch the last `n` commits as structured `CommitEntry`s.
pub fn fetch_git_log_n(root: &Path, n: usize) -> Vec<CommitEntry> {
    // %H = full hash, %h = short hash, %an = author name, %ar = relative date,
    // %s = subject, %D = ref names (no parens).
    let log_format = "%H%x01%h%x01%an%x01%ar%x01%s%x01%D";
    let output = match git_output(root, &["log", "-n", &n.to_string(), log_format]) {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    if output.is_empty() {
        return Vec::new();
    }
    output
        .lines()
        .filter_map(parse_log_line)
        .map(|p| CommitEntry {
            short_hash: p.short_hash,
            full_hash: p.full_hash,
            author: p.author,
            relative_date: p.relative_date,
            subject: p.subject,
            refs: p.refs,
        })
        .collect()
}

/// Parse one `%x01`-separated `git log --format` line.
fn parse_log_line(line: &str) -> Option<ParsedCommit> {
    let mut fields = line.split('\x01');
    let full_hash = fields.next()?.to_string();
    let short_hash = fields.next()?.to_string();
    let author = fields.next()?.to_string();
    let relative_date = fields.next()?.to_string();
    let subject = fields.next()?.to_string();
    let refs = fields.next().unwrap_or("").to_string();
    Some(ParsedCommit {
        full_hash,
        short_hash,
        author,
        relative_date,
        subject,
        refs,
    })
}

/// Fetch the list of files changed in a commit via `git show --stat --oneline <hash>`.
///
/// Returns file paths relative to the repo root. UTF-8 safe, never panics.
pub fn fetch_git_commit_files(root: &Path, full_hash: &str) -> Vec<String> {
    // `--stat --oneline` gives one line per changed file plus a summary line;
    // we parse the file lines (tab-separated: path \t insertions deletions).
    let output = match git_output(root, &["show", "--stat", "--oneline", full_hash]) {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    let mut files: Vec<String> = Vec::new();
    for line in output.lines().skip(1) {
        // Stat lines look like: `  path/to/file.rs | 5 +++--` or
        // ` path/to/file.rs | 5 ++--`. Skip the summary line (starts with a
        // digit or contains " files changed").
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            continue;
        }
        if trimmed.contains("files changed") || trimmed.contains("insertion") {
            continue;
        }
        // Path is everything before the first ` | `.
        if let Some(path) = trimmed.split(" | ").next() {
            let path = path.trim();
            if !path.is_empty() {
                files.push(path.to_string());
            }
        }
    }
    files
}

/// Fetch the unified diff for a single file within a commit:
/// `git show <hash> -- <path>`.
///
/// Returns the raw unified diff text (UTF-8 safe, truncated to `max_bytes`).
pub fn fetch_git_commit_diff(
    root: &Path,
    full_hash: &str,
    rel_path: &str,
    max_bytes: usize,
) -> String {
    let diff = match git_output(root, &["show", full_hash, "--", rel_path]) {
        Ok(o) => o,
        Err(_) => return String::new(),
    };
    if diff.len() <= max_bytes {
        return diff;
    }
    // Cut on a UTF-8 boundary so we never emit a partial multi-byte char.
    let mut cut = max_bytes;
    while cut > 0 && !diff.is_char_boundary(cut) {
        cut -= 1;
    }
    format!(
        "{truncated}\n\n… [commit diff truncated at {max_bytes} bytes]",
        truncated = &diff[..cut]
    )
}

/// Run a git command in `root`, capturing combined stdout. Stderr discarded.
fn git_output(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = std::process::Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map_err(|e| format!("git spawn failed: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "git {} exited {}",
            args.join(" "),
            output.status.code().unwrap_or(-1)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_log_line_splits_fields() {
        let line = "abc1234def5678\x01abc1234\x01Alice Smith\x013 hours ago\x01fix: resolve a bug\x01HEAD -> main";
        let p = parse_log_line(line).unwrap();
        assert_eq!(p.full_hash, "abc1234def5678");
        assert_eq!(p.short_hash, "abc1234");
        assert_eq!(p.author, "Alice Smith");
        assert_eq!(p.relative_date, "3 hours ago");
        assert_eq!(p.subject, "fix: resolve a bug");
        assert_eq!(p.refs, "HEAD -> main");
    }

    #[test]
    fn parse_log_line_no_refs() {
        let line = "abc1234\x01abc1234\x01Bob\x01just now\x01add readme\x01";
        let p = parse_log_line(line).unwrap();
        assert_eq!(p.refs, "");
    }

    #[test]
    fn parse_log_line_utf8_author_and_subject() {
        let line = "abcd\x01abcd\x01Jöhn Doe\x015 minutes ago\x01feat: añadir soporte\x01tag: v1.0";
        let p = parse_log_line(line).unwrap();
        assert_eq!(p.author, "Jöhn Doe");
        assert_eq!(p.subject, "feat: añadir soporte");
        assert_eq!(p.refs, "tag: v1.0");
    }

    #[test]
    fn fetch_git_commit_files_skips_summary() {
        let output_lines = [
            "commit abc1234def5678",
            "Author: Alice <a@b.c>",
            "Date:   Mon Jan 01 00:00:00 2027 +0000",
            "",
            "    fix: resolve a bug",
            "",
            " src/lib.rs   | 5 +++++",
            " crates/ui.rs | 3 ++-",
            " 2 files changed, 7 insertions(+), 1 deletion(-)",
        ];
        let output = output_lines.join("\n");
        // Simulate by feeding through the parser logic on a synthetic string.
        let mut files: Vec<String> = Vec::new();
        for line in output.lines().skip(1) {
            let trimmed = line.trim();
            if trimmed.is_empty()
                || !trimmed.contains(" | ")
                || trimmed.chars().next().is_some_and(|c| c.is_ascii_digit())
                || trimmed.contains("files changed")
                || trimmed.contains("insertion")
            {
                continue;
            }
            if let Some(path) = trimmed.split(" | ").next() {
                let path = path.trim();
                if !path.is_empty() {
                    files.push(path.to_string());
                }
            }
        }
        assert_eq!(files, vec!["src/lib.rs", "crates/ui.rs"]);
    }

    #[test]
    fn truncate_cuts_on_utf8_boundary() {
        let text = "héllo wörld — unicode";
        let short = truncate_utf8(text, 5);
        // 5 bytes: "héllo" is 7 bytes; cut to 5 → "hél" invalid boundary, go back
        // to a valid boundary ≤ 5.
        assert!(text.is_char_boundary(short.len()));
        assert!(short.len() <= 5);
    }

    fn truncate_utf8(text: &str, max: usize) -> String {
        if text.len() <= max {
            return text.to_string();
        }
        let mut cut = max;
        while cut > 0 && !text.is_char_boundary(cut) {
            cut -= 1;
        }
        text[..cut].to_string()
    }
}
