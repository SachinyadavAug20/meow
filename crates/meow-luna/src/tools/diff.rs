//! Unified diff generation for proposed file edits.
//!
//! Pure `std`, zero dependencies. Produces a standard unified-diff hunk that
//! the UI can render and the user can approve before any write to disk.
//!
//! The line-diff is an exact LCS (longest-common-subsequence) diff with true
//! 1-based hunk offsets, merging adjacent hunks whose separating context run is
//! `<= 3` lines so the output stays compact and minimal.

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

/// Kind of a single edit step recovered from the LCS backtrace.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EditKind {
    Context, // line present in both files at the same relative position
    Remove,  // line only in `old`
    Add,     // line only in `new`
}

/// Line-oriented diff of two string slices using an exact LCS dynamic program.
/// Returns hunks in old-file order with true 1-based offsets. Adjacent hunks
/// separated by `<= 3` context lines are merged into a single hunk.
fn diff_lines(old: &[&str], new: &[&str]) -> Vec<Hunk> {
    let n = old.len();
    let m = new.len();

    // LCS DP table, flat row-major: dp[(i)*(m+1) + j] = LCS length of
    // old[..i] and new[..j].
    let mut dp = vec![0usize; (n + 1) * (m + 1)];
    for i in 1..=n {
        let base_i = i * (m + 1);
        let base_im1 = (i - 1) * (m + 1);
        for j in 1..=m {
            dp[base_i + j] = if old[i - 1] == new[j - 1] {
                dp[base_im1 + (j - 1)] + 1
            } else {
                dp[base_im1 + j].max(dp[base_i + (j - 1)])
            };
        }
    }

    // Backtrace the LCS into an ordered edit script (old-file order).
    let mut edits: Vec<(EditKind, usize, usize)> = Vec::with_capacity(n + m);
    let mut i = n;
    let mut j = m;
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && old[i - 1] == new[j - 1] {
            edits.push((EditKind::Context, i - 1, j - 1));
            i -= 1;
            j -= 1;
        } else if i > 0 && (j == 0 || dp[(i - 1) * (m + 1) + j] >= dp[i * (m + 1) + (j - 1)]) {
            edits.push((EditKind::Remove, i - 1, j));
            i -= 1;
        } else {
            edits.push((EditKind::Add, i, j - 1));
            j -= 1;
        }
    }
    edits.reverse();

    build_hunks(old, new, &edits)
}

/// Group an ordered edit script into hunks with true 1-based offsets.
///
/// Each hunk opens at a change, pulls in up to 3 trailing context lines, and
/// merges with the next change if they're separated by `<= 3` context lines.
/// A context run longer than 3 closes the current hunk and starts a new one.
fn build_hunks(old: &[&str], new: &[&str], edits: &[(EditKind, usize, usize)]) -> Vec<Hunk> {
    let mut hunks: Vec<Hunk> = Vec::new();
    let mut cur: Option<Hunk> = None;
    // Context lines since the last change (capped at 3). Used as trailing
    // context for the current hunk, or as leading context (sliding window of
    // the last 3 lines) before the first hunk.
    let mut ctx_tail: Vec<DiffLine> = Vec::new();
    // Consecutive context lines since the last change (only gated while a
    // hunk is open; > 3 closes the hunk).
    let mut ctx_run: usize = 0;
    // Number of old/new lines consumed so far (before the current edit).
    let mut old_consumed: usize = 0;
    let mut new_consumed: usize = 0;

    for (kind, oi, ni) in edits {
        match kind {
            EditKind::Context => {
                let line = DiffLine::Context(old[*oi].to_string());
                if cur.is_some() {
                    if ctx_run < 3 {
                        ctx_tail.push(line);
                        ctx_run += 1;
                    } else {
                        // 4th consecutive context line: close the current hunk
                        // with its trailing context, then start a fresh context
                        // run that may become leading context of the next hunk.
                        flush_hunk(&mut hunks, &mut cur, &mut ctx_tail, &mut ctx_run);
                        ctx_tail.push(line);
                        ctx_run = 1;
                    }
                } else {
                    // Leading context before any hunk: sliding window of 3.
                    if ctx_tail.len() >= 3 {
                        ctx_tail.remove(0);
                    }
                    ctx_tail.push(line);
                }
                old_consumed += 1;
                new_consumed += 1;
            }
            EditKind::Remove => {
                let line = DiffLine::Remove(old[*oi].to_string());
                open_or_extend(
                    &mut hunks,
                    &mut cur,
                    &mut ctx_tail,
                    &mut ctx_run,
                    old_consumed,
                    new_consumed,
                    line,
                );
                old_consumed += 1;
            }
            EditKind::Add => {
                let line = DiffLine::Add(new[*ni].to_string());
                open_or_extend(
                    &mut hunks,
                    &mut cur,
                    &mut ctx_tail,
                    &mut ctx_run,
                    old_consumed,
                    new_consumed,
                    line,
                );
                new_consumed += 1;
            }
        }
    }

    // Flush the final hunk with up to 3 trailing context lines.
    flush_hunk(&mut hunks, &mut cur, &mut ctx_tail, &mut ctx_run);

    hunks
}

/// Close `cur` (if any), appending up to 3 buffered trailing-context lines,
/// and push it onto `hunks`.
fn flush_hunk(
    hunks: &mut Vec<Hunk>,
    cur: &mut Option<Hunk>,
    ctx_tail: &mut Vec<DiffLine>,
    ctx_run: &mut usize,
) {
    if let Some(mut h) = cur.take() {
        for cl in ctx_tail.drain(..).take(3) {
            h.lines.push(cl);
        }
        finalize_hunk(&mut h);
        hunks.push(h);
    }
    ctx_tail.clear();
    *ctx_run = 0;
}

/// Open a new hunk at `line` or extend the current one.
///
/// If a hunk is open, buffered context is flushed as trailing context first
/// (merging changes separated by `<= 3` context lines into one hunk). If no
/// hunk is open, buffered context becomes leading context.
fn open_or_extend(
    hunks: &mut Vec<Hunk>,
    cur: &mut Option<Hunk>,
    ctx_tail: &mut Vec<DiffLine>,
    ctx_run: &mut usize,
    old_consumed: usize,
    new_consumed: usize,
    line: DiffLine,
) {
    match cur {
        Some(h) => {
            // Flush buffered context as trailing context, merging into current
            // hunk (<= 3 context lines => single hunk).
            for cl in ctx_tail.drain(..).take(3) {
                h.lines.push(cl);
            }
            h.lines.push(line);
        }
        None => {
            // Leading context: prepend up to 3 buffered context lines.
            let lead = ctx_tail.len().min(3);
            let old_start = old_consumed.saturating_sub(lead) + 1;
            let new_start = new_consumed.saturating_sub(lead) + 1;
            let mut h = Hunk {
                old_start,
                old_lines: 0,
                new_start,
                new_lines: 0,
                lines: Vec::new(),
            };
            for cl in ctx_tail.drain(..).take(lead) {
                h.lines.push(cl);
            }
            h.lines.push(line);
            *cur = Some(h);
        }
    }
    *ctx_run = 0;
    let _ = hunks;
}

fn finalize_hunk(h: &mut Hunk) {
    h.old_lines = h
        .lines
        .iter()
        .filter(|l| matches!(l, DiffLine::Context(_) | DiffLine::Remove(_)))
        .count();
    h.new_lines = h
        .lines
        .iter()
        .filter(|l| matches!(l, DiffLine::Context(_) | DiffLine::Add(_)))
        .count();
}
