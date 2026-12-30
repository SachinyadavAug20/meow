//! Unified diff hunk parsing and single-hunk application.
//!
//! Pure `std`, zero dependencies. Parses a unified diff's hunks and applies a
//! single hunk to existing file content, used for per-hunk accept/reject.

/// A single diff hunk header and its changed lines.
#[derive(Debug, Clone, Default)]
pub struct Hunk {
    pub old_start: usize,
    pub old_lines: usize,
    pub new_start: usize,
    pub new_lines: usize,
    pub lines: Vec<DiffLine>,
}

/// A single line within a hunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffLine {
    Context(String),
    Add(String),
    Remove(String),
}

/// Parse a unified diff's hunks (everything after the `---`/`+++` file
/// headers) into [`Hunk`] structures. Returns an empty vector when there are
/// no hunks.
pub fn parse_unified_diff(diff: &str) -> Vec<Hunk> {
    let mut hunks: Vec<Hunk> = Vec::new();
    for line in diff.lines() {
        if line.starts_with("@@") {
            // Header: `@@ -old_start,old_lines +new_start,new_lines @@`
            let header = line.strip_prefix("@@").and_then(|h| h.strip_suffix("@@"));
            let Some((left, right)) = header.and_then(|h| h.split_once('+')) else {
                continue;
            };
            let old_part = left
                .trim_start()
                .strip_prefix('-')
                .unwrap_or(left.trim_start());
            let (old_start, old_lines) = parse_span(old_part);
            let (new_start, new_lines) = parse_span(right.trim_start());
            hunks.push(Hunk {
                old_start,
                old_lines,
                new_start,
                new_lines,
                lines: Vec::new(),
            });
            continue;
        }
        if let Some(hunk) = hunks.last_mut() {
            if let Some(rest) = line.strip_prefix(' ') {
                hunk.lines.push(DiffLine::Context(rest.to_string()));
            } else if let Some(rest) = line.strip_prefix('+') {
                hunk.lines.push(DiffLine::Add(rest.to_string()));
            } else if let Some(rest) = line.strip_prefix('-') {
                hunk.lines.push(DiffLine::Remove(rest.to_string()));
            }
        }
    }
    hunks
}

/// Parse a span like `3,2` or `3` into `(start, count)`.
fn parse_span(span: &str) -> (usize, usize) {
    let span = span.trim();
    let (start, count) = span.split_once(',').unwrap_or((span, "1"));
    let start: usize = start.trim().parse().unwrap_or(1);
    let count: usize = count.trim().parse().unwrap_or(1);
    (start, count)
}

/// Apply a single hunk to `old` content, returning the new content.
///
/// Returns `None` when the hunk's context/removal lines don't match `old` at
/// the expected location (edit conflict), so the caller can reject the hunk.
pub fn apply_hunk(old: &str, hunk: &Hunk) -> Option<String> {
    let old_lines: Vec<&str> = old.lines().collect();
    let start = hunk.old_start.saturating_sub(1); // 1-based to 0-based
    let mut new_lines: Vec<&str> = Vec::new();
    // Lines before the hunk carry over unchanged.
    new_lines.extend(old_lines.iter().take(start));
    let mut old_idx = start;

    for line in &hunk.lines {
        match line {
            DiffLine::Context(t) | DiffLine::Remove(t) => {
                if old_idx >= old_lines.len() || old_lines[old_idx] != t.as_str() {
                    return None; // context/removal mismatch -> edit conflict
                }
                if matches!(line, DiffLine::Context(_)) {
                    new_lines.push(t.as_str());
                }
                old_idx += 1;
            }
            DiffLine::Add(t) => {
                new_lines.push(t.as_str());
            }
        }
    }
    // Append any remaining old lines after the hunk.
    new_lines.extend(old_lines.iter().skip(old_idx));
    Some(new_lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_unified_diff_extracts_hunks() {
        let diff = "--- a/foo.rs\n+++ b/foo.rs\n\
                    @@ -1,3 +1,3 @@\n context\n-old\n+new\n context\n\
                    @@ -10,2 +10,2 @@\n ctx\n-remove\n";
        let hunks = parse_unified_diff(diff);
        assert_eq!(hunks.len(), 2);
        assert_eq!(hunks[0].old_start, 1);
        assert_eq!(hunks[0].new_start, 1);
        assert_eq!(hunks[0].lines.len(), 4);
        assert_eq!(hunks[1].old_start, 10);
    }

    #[test]
    fn apply_hunk_replaces_removed_with_added() {
        let old = "alpha\nbeta\ngamma\ndelta";
        let diff = "@@ -2,2 +2,2 @@\n beta\n-gamma\n+gamma2\n";
        let hunks = parse_unified_diff(diff);
        assert_eq!(hunks.len(), 1);
        let result = apply_hunk(old, &hunks[0]).unwrap();
        assert_eq!(result, "alpha\nbeta\ngamma2\ndelta");
    }

    #[test]
    fn apply_hunk_conflict_returns_none() {
        let old = "alpha\nbeta\ngamma\ndelta";
        let diff = "@@ -2,2 +2,2 @@\n beta\n-WRONG\n+gamma2\n";
        let hunks = parse_unified_diff(diff);
        assert!(apply_hunk(old, &hunks[0]).is_none());
    }

    #[test]
    fn apply_hunk_pure_insert_at_start() {
        let old = "beta\ngamma";
        let diff = "@@ -1,0 +1,1 @@\n+alpha\n";
        let hunks = parse_unified_diff(diff);
        let result = apply_hunk(old, &hunks[0]).unwrap();
        assert_eq!(result, "alpha\nbeta\ngamma");
    }
}
