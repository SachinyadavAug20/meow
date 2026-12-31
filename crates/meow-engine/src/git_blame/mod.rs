//! Pure-Rust git blame and hunk-diff extraction.
//!
//! Shells out to `git` via `std::process::Command` (zero `tokio`/`gpui`/`rmpv`/`nvim`)
//! and parses `git blame --porcelain` and `git diff -U3` output. All functions
//! are blocking process calls; callers own scheduling (background thread +
//! timer drain for non-blocking UI).

use std::path::Path;

pub mod inline;

/// Blame information for a single line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlameInfo {
    /// Full commit hash (40 hex chars), or all-zeros for uncommitted lines.
    pub commit: String,
    /// Author name.
    pub author: String,
    /// Author date (human-readable, from `git blame`).
    pub date: String,
    /// Commit summary (first line of the commit message).
    pub summary: String,
}

/// The all-zeros commit hash used by `git blame` for uncommitted lines.
#[allow(dead_code)]
const UNCOMMITTED: &str = "0000000000000000000000000000000000000000";

/// Parse `git blame -L <n>,<n> --porcelain -- <path>` output into a [`BlameInfo`].
///
/// Returns `None` when the output is empty or malformed. Uncommitted lines
/// (all-zeros commit) are reported with `commit = "00000000..."` and the
/// caller can display "Not Committed Yet".
pub fn parse_porcelain_blame(output: &str) -> Option<BlameInfo> {
    let mut lines = output.lines();
    // First line is the 40-char commit hash.
    let commit = lines.next()?.trim().to_string();
    if commit.len() != 40 {
        return None;
    }

    let mut author = String::new();
    let mut date = String::new();
    let mut summary = String::new();

    for line in &mut lines {
        if let Some(rest) = line.strip_prefix("author ") {
            author = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("author-time ") {
            // Convert unix timestamp to a readable date.
            let ts: i64 = rest.trim().parse().unwrap_or(0);
            date = format_unix_date(ts);
        } else if let Some(rest) = line.strip_prefix("summary ") {
            summary = rest.trim().to_string();
        } else if line.starts_with("filename ") {
            // Header section ends at filename; stop scanning.
            break;
        }
    }

    if author.is_empty() {
        author = "Unknown".to_string();
    }
    if summary.is_empty() {
        summary = "(no summary)".to_string();
    }

    Some(BlameInfo {
        commit,
        author,
        date,
        summary,
    })
}

/// Format a unix timestamp as a short date string.
fn format_unix_date(ts: i64) -> String {
    // Use a simple, dependency-free formatting: seconds since epoch → days.
    // Good enough for a status-bar blame summary.
    let secs = ts.rem_euclid(86400 * 365 * 4); // wrap at ~4 years for display
    let days = secs / 86400;
    if days == 0 {
        "today".to_string()
    } else if days == 1 {
        "1 day ago".to_string()
    } else {
        format!("{days} days ago")
    }
}

/// Run `git blame -L <line>,<line> --porcelain -- <path>` in `root` and parse
/// the result.
pub fn fetch_blame_line(
    root: &Path,
    rel_path: &str,
    line_1based: usize,
) -> Result<BlameInfo, String> {
    let output = std::process::Command::new("git")
        .args([
            "blame",
            "-L",
            &format!("{line_1based},{line_1based}"),
            "--porcelain",
            "--",
            rel_path,
        ])
        .current_dir(root)
        .output()
        .map_err(|e| format!("failed to run git blame: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git blame failed: {stderr}"));
    }

    let text = String::from_utf8_lossy(&output.stdout);
    parse_porcelain_blame(&text)
        .ok_or_else(|| format!("git blame returned no data for line {line_1based}"))
}

/// Parse a unified-diff hunk header `@@ -a,b +c,d @@` into `(a, b, c, d)`.
///
/// `a`/`b` = old-file start line and count; `c`/`d` = new-file start line and
/// count. Missing counts default to 1.
fn parse_hunk_header(header: &str) -> Option<(usize, usize, usize, usize)> {
    let inner = header.strip_prefix("@@ ")?;
    let inner = inner.strip_suffix(" @@")?;
    let (old_part, new_part) = inner.split_once('+')?;
    let (old_start, old_count) = parse_old(old_part.trim())?;
    let (new_start, new_count) = parse_new(new_part.trim())?;
    Some((old_start, old_count, new_start, new_count))
}

fn parse_old(part: &str) -> Option<(usize, usize)> {
    let part = part.strip_prefix('-')?;
    if let Some((start, count)) = part.split_once(',') {
        let start: usize = start.parse().ok()?;
        let count: usize = count.parse().ok()?;
        Some((start, count))
    } else {
        let start: usize = part.parse().ok()?;
        Some((start, 1))
    }
}

fn parse_new(part: &str) -> Option<(usize, usize)> {
    // new part may have a trailing section name after `@@`, e.g. `+5,3 @@ func()`
    let part = part.split_whitespace().next()?;
    if let Some((start, count)) = part.split_once(',') {
        let start: usize = start.parse().ok()?;
        let count: usize = count.parse().ok()?;
        Some((start, count))
    } else {
        let start: usize = part.parse().ok()?;
        Some((start, 1))
    }
}

/// Extract the hunk lines covering `target_line_1based` (1-based line in the
/// *new* file) from a unified diff string.
///
/// Returns the hunk's lines (including the `@@` header), capped at 40 lines.
/// Returns `None` when no hunk covers the target line.
pub fn extract_hunk_for_line(unified_diff: &str, target_line_1based: usize) -> Option<Vec<String>> {
    let mut hunk_lines: Vec<String> = Vec::new();
    let mut in_target_hunk = false;

    for line in unified_diff.lines() {
        if line.starts_with("@@ ") {
            if in_target_hunk {
                break;
            }
            let Some((_old_start, _old_count, new_start, new_count)) = parse_hunk_header(line)
            else {
                continue;
            };
            let new_end = new_start.saturating_add(new_count.saturating_sub(1));
            if new_start <= target_line_1based && target_line_1based <= new_end {
                in_target_hunk = true;
                hunk_lines.push(line.to_string());
            }
        } else if in_target_hunk {
            if line.starts_with(' ') || line.starts_with('+') || line.starts_with('-') {
                hunk_lines.push(line.to_string());
                if hunk_lines.len() >= 40 {
                    break;
                }
            } else {
                break;
            }
        }
    }

    if hunk_lines.is_empty() {
        None
    } else {
        Some(hunk_lines)
    }
}

/// Run `git diff -U3 -- <path>` in `root` and extract the hunk covering
/// `target_line_1based` (1-based line in the current/new file).
///
/// Returns `Ok(None)` when the file has no uncommitted changes covering the
/// line (i.e. the line is unchanged vs HEAD).
pub fn fetch_hunk_at_line(
    root: &Path,
    rel_path: &str,
    target_line_1based: usize,
) -> Result<Option<Vec<String>>, String> {
    let output = std::process::Command::new("git")
        .args(["diff", "-U3", "--", rel_path])
        .current_dir(root)
        .output()
        .map_err(|e| format!("failed to run git diff: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git diff failed: {stderr}"));
    }

    let text = String::from_utf8_lossy(&output.stdout);
    if text.trim().is_empty() {
        return Ok(None);
    }

    Ok(extract_hunk_for_line(&text, target_line_1based))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_porcelain_blame_committed_line() {
        let output = "c93f6c1e8f6e3f8a2b3c4d5e6f7a8b9c0d1e2f3a\nauthor Alice Engineer\nauthor-mail <alice@example.com>\nauthor-time 1690000000 +0000\nauthor-tz +0000\ncommitter Alice Engineer\ncommitter-mail <alice@example.com>\ncommit-time 1690000000 +0000\ncommit-tz +0000\nsummary Fix the login flow\nfilename src/lib.rs\n let x = 1;\n";
        let info = parse_porcelain_blame(output).expect("should parse");
        assert_eq!(info.commit, "c93f6c1e8f6e3f8a2b3c4d5e6f7a8b9c0d1e2f3a");
        assert_eq!(info.author, "Alice Engineer");
        assert_eq!(info.summary, "Fix the login flow");
        assert!(!info.date.is_empty());
    }

    #[test]
    fn parse_porcelain_blame_uncommitted_line() {
        let output = "0000000000000000000000000000000000000000\nauthor Nobody\nauthor-mail <nobody@example.com>\nauthor-time 0 +0000\nauthor-tz +0000\nsummary Not committed yet\nfilename src/lib.rs\n let x = 1;\n";
        let info = parse_porcelain_blame(output).expect("should parse");
        assert_eq!(info.commit, UNCOMMITTED);
        assert_eq!(info.author, "Nobody");
        assert_eq!(info.summary, "Not committed yet");
    }

    #[test]
    fn parse_porcelain_blame_empty_returns_none() {
        assert!(parse_porcelain_blame("").is_none());
        assert!(parse_porcelain_blame("short").is_none());
    }

    #[test]
    fn extract_hunk_for_line_matching_hunk() {
        let diff = "@@ -1,3 +1,4 @@\n line1\n-line2\n+line2a\n+line2b\n line3\n@@ -10,2 +11,3 @@\n line10\n+line10a\n line11\n";
        // Line 2 is in the first hunk (new file lines 1-4).
        let hunk = extract_hunk_for_line(diff, 2).expect("should find hunk");
        assert!(hunk.iter().any(|l| l.starts_with("@@")));
        assert!(hunk.iter().any(|l| l == "+line2a"));
        assert!(hunk.len() <= 40);
    }

    #[test]
    fn extract_hunk_for_line_multi_hunk_selection() {
        let diff = "@@ -1,3 +1,4 @@\n line1\n-line2\n+line2a\n line3\n@@ -10,2 +11,3 @@\n line10\n+line10a\n line11\n";
        // Line 11 is in the second hunk (new file lines 11-13).
        let hunk = extract_hunk_for_line(diff, 11).expect("should find hunk");
        assert!(hunk.iter().any(|l| l == "+line10a"));
        assert!(!hunk.iter().any(|l| l == "+line2a"));
    }

    #[test]
    fn extract_hunk_for_line_non_matching_returns_none() {
        let diff = "@@ -1,3 +1,4 @@\n line1\n-line2\n+line2a\n line3\n";
        assert!(extract_hunk_for_line(diff, 100).is_none());
    }

    #[test]
    fn parse_hunk_header_counts() {
        let (a, b, c, d) = parse_hunk_header("@@ -5,3 +7,2 @@").expect("should parse");
        assert_eq!((a, b, c, d), (5, 3, 7, 2));
        // Default count of 1 when omitted.
        let (a, b, c, d) = parse_hunk_header("@@ -5 +7 @@").expect("should parse");
        assert_eq!((a, b, c, d), (5, 1, 7, 1));
    }

    #[test]
    fn is_uncommitted_constant() {
        assert_eq!(UNCOMMITTED.len(), 40);
        assert!(UNCOMMITTED.chars().all(|c| c == '0'));
    }
}
