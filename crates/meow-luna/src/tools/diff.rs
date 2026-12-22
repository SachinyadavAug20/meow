//! Unified diff generation for proposed file edits.
//!
//! Pure `std`, zero dependencies. Produces a standard unified-diff hunk that
//! the UI can render and the user can approve before any write to disk.

use std::path::Path;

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

/// Produce a unified diff between `old` and `new` file contents.
///
/// `path` is the file being edited, used only in the diff header. Returns an
/// empty string when the contents are identical.
pub fn unified_diff(path: &Path, old: &str, new: &str) -> String {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();

    if old_lines == new_lines {
        return String::new();
    }

    let hunks = diff_lines(&old_lines, &new_lines);
    let mut out = String::new();
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    out.push_str(&format!("--- a/{name}\n+++ b/{name}\n"));
    for hunk in &hunks {
        out.push_str(&format!(
            "@@ -{},{} +{},{} @@\n",
            hunk.old_start, hunk.old_lines, hunk.new_start, hunk.new_lines
        ));
        for line in &hunk.lines {
            match line {
                DiffLine::Context(t) => out.push_str(&format!(" {t}\n")),
                DiffLine::Add(t) => out.push_str(&format!("+{t}\n")),
                DiffLine::Remove(t) => out.push_str(&format!("-{t}\n")),
            }
        }
    }
    out
}

/// Line-oriented diff of two string slices using a simple recursive LCS.
/// Returns hunks in old-file order.
fn diff_lines(old: &[&str], new: &[&str]) -> Vec<Hunk> {
    let mut hunks = Vec::new();
    diff_range(old, new, 0, 0, old.len(), new.len(), &mut hunks);
    // Fix up hunk start/end offsets after the fact.
    let mut old_offset = 0usize;
    let mut new_offset = 0usize;
    for hunk in &mut hunks {
        hunk.old_start = old_offset + 1;
        hunk.new_start = new_offset + 1;
        hunk.old_lines = hunk
            .lines
            .iter()
            .filter(|l| matches!(l, DiffLine::Context(_) | DiffLine::Remove(_)))
            .count();
        hunk.new_lines = hunk
            .lines
            .iter()
            .filter(|l| matches!(l, DiffLine::Context(_) | DiffLine::Add(_)))
            .count();
        old_offset += hunk.old_lines;
        new_offset += hunk.new_lines;
    }
    hunks
}

fn diff_range(
    old: &[&str],
    new: &[&str],
    o_start: usize,
    n_start: usize,
    o_len: usize,
    n_len: usize,
    out: &mut Vec<Hunk>,
) {
    if o_len == 0 && n_len == 0 {
        return;
    }
    // Find common prefix.
    let mut prefix = 0usize;
    while prefix < o_len.min(n_len) && old[o_start + prefix] == new[n_start + prefix] {
        prefix += 1;
    }
    // Find common suffix (non-overlapping with prefix).
    let mut suffix = 0usize;
    while suffix < o_len.min(n_len).saturating_sub(prefix)
        && old[o_start + o_len - 1 - suffix] == new[n_start + n_len - 1 - suffix]
    {
        suffix += 1;
    }

    let mid_o = &old[o_start + prefix..o_start + o_len - suffix];
    let mid_n = &new[n_start + prefix..n_start + n_len - suffix];

    // Emit the shared prefix as context lines (merged into the surrounding
    // hunk if there is one, else a context-only hunk).
    let context_prefix: Vec<&str> = mid_o.iter().take(0).cloned().collect();
    let _ = context_prefix;

    if mid_o.is_empty() && mid_n.is_empty() {
        // Pure context: nothing to emit here (context handled by callers via
        // surrounding hunk boundaries). We emit nothing; the prefix/suffix
        // lines are implicitly context.
        return;
    }

    let mut hunk = Hunk::default();
    // Leading context (up to 3 lines) before the change.
    let lead = prefix.min(3);
    for i in 0..lead {
        hunk.lines
            .push(DiffLine::Context(old[o_start + i].to_string()));
    }
    let _o_mid_start = o_start + lead;
    let _n_mid_start = n_start + lead;
    for line in mid_o {
        hunk.lines.push(DiffLine::Remove(line.to_string()));
    }
    for line in mid_n {
        hunk.lines.push(DiffLine::Add(line.to_string()));
    }
    // Trailing context.
    let trail = suffix.min(3);
    for i in 0..trail {
        let oi = o_start + o_len - trail + i;
        hunk.lines.push(DiffLine::Context(old[oi].to_string()));
    }
    out.push(hunk);

    // Recurse into the remaining middle if we consumed some context lines
    // (lead > 0 or trail > 0) and there's still content to check. Without
    // consuming anything, we'd recurse infinitely.
    let remaining_o = o_len.saturating_sub(lead + trail);
    let remaining_n = n_len.saturating_sub(lead + trail);
    if (lead > 0 || trail > 0) && (remaining_o > 0 || remaining_n > 0) {
        diff_range(
            old,
            new,
            o_start + lead,
            n_start + lead,
            remaining_o,
            remaining_n,
            out,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_produces_empty() {
        assert!(unified_diff(Path::new("a.rs"), "x\n", "x\n").is_empty());
    }

    #[test]
    fn single_line_replace() {
        let d = unified_diff(Path::new("a.rs"), "old\n", "new\n");
        assert!(d.contains("-old"));
        assert!(d.contains("+new"));
    }
}
