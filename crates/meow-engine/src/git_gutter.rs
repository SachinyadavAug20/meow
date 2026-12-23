//! Pure-Rust git diff engine for the live gutter.
//!
//! Computes per-line change classification (`Added` / `Modified` /
//! `DeletedBelow`) between the committed version of a file (`git show
//! HEAD:<path>`) and its working-tree contents, plus hunk navigation
//! (`next_hunk_line` / `prev_hunk_line`). All of it runs off the UI thread so
//! the editor never blocks on git.

use std::collections::HashMap;
use std::path::Path;

/// Classification of a single editor line relative to `HEAD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitLineChange {
    /// Line was added (present in working tree, absent in HEAD).
    Added,
    /// Line was modified (a HEAD line replaced at the same position).
    Modified,
    /// A HEAD line was deleted just above this position.
    DeletedBelow,
}

impl GitLineChange {
    /// Two-character badge used by the gutter indicator (`+` / `~` / `-`).
    pub fn badge(self) -> &'static str {
        match self {
            GitLineChange::Added => "+",
            GitLineChange::Modified => "~",
            GitLineChange::DeletedBelow => "-",
        }
    }
}

/// One step of the edit script transforming `head` into `current`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiffOp {
    Equal,
    Delete,
    Insert,
}

/// Compute per-line changes between `head_text` (committed at HEAD) and
/// `current_text` (working tree). Keys are 0-based line indices into the
/// *current* file.
///
/// Returns an empty map when either side exceeds 10_000 lines so huge files
/// stay instant on constrained machines.
pub fn compute_line_diff(head_text: &str, current_text: &str) -> HashMap<usize, GitLineChange> {
    let head_lines: Vec<&str> = head_text.split('\n').collect();
    let cur_lines: Vec<&str> = current_text.split('\n').collect();
    if head_lines.len() > 10_000 || cur_lines.len() > 10_000 {
        return HashMap::new();
    }
    let ops = myers_diff(&head_lines, &cur_lines);
    let mut changes = HashMap::new();
    let mut ci = 0usize;
    let mut i = 0;
    while i < ops.len() {
        match ops[i] {
            DiffOp::Equal => ci += 1,
            DiffOp::Insert => {
                changes.insert(ci, GitLineChange::Added);
                ci += 1;
            }
            DiffOp::Delete => {
                // A delete immediately followed by an insert at the same
                // current position is a modification of that line.
                if i + 1 < ops.len() && matches!(ops[i + 1], DiffOp::Insert) {
                    changes.insert(ci, GitLineChange::Modified);
                    ci += 1;
                    i += 2;
                    continue;
                }
                changes.insert(ci, GitLineChange::DeletedBelow);
            }
        }
        i += 1;
    }
    changes
}

/// Fetch the committed contents of `file_path` at HEAD from the git repository
/// rooted at `workspace_root`.
///
/// Returns `None` when the directory is not a git repo, the path is
/// untracked, or the content looks binary (contains a NUL byte).
pub fn fetch_head_content(workspace_root: &Path, file_path: &Path) -> Option<String> {
    let rel = file_path.strip_prefix(workspace_root).ok()?.to_str()?;
    let output = std::process::Command::new("git")
        .arg("show")
        .arg(format!("HEAD:{rel}"))
        .current_dir(workspace_root)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = output.stdout;
    if stdout.contains(&0u8) {
        return None;
    }
    String::from_utf8(stdout).ok()
}

/// Move the cursor to the first line of the next hunk strictly after
/// `current_line`, skipping contiguous lines within the same hunk. `None` when
/// there is no later hunk.
pub fn next_hunk_line(
    changes: &HashMap<usize, GitLineChange>,
    current_line: usize,
) -> Option<usize> {
    let mut lines: Vec<usize> = changes.keys().copied().collect();
    lines.sort_unstable();
    let hunks = group_hunks(&lines);
    hunks
        .into_iter()
        .find(|(start, _)| *start > current_line)
        .map(|(start, _)| start)
}

/// Move the cursor to the first line of the previous hunk strictly before
/// `current_line`. `None` when there is no earlier hunk.
pub fn prev_hunk_line(
    changes: &HashMap<usize, GitLineChange>,
    current_line: usize,
) -> Option<usize> {
    let mut lines: Vec<usize> = changes.keys().copied().collect();
    lines.sort_unstable();
    let hunks = group_hunks(&lines);
    hunks
        .into_iter()
        .rev()
        .find(|(_, end)| *end < current_line)
        .map(|(start, _)| start)
}

/// Group sorted changed line indices into contiguous `(start, end)` hunks.
fn group_hunks(lines: &[usize]) -> Vec<(usize, usize)> {
    let mut hunks: Vec<(usize, usize)> = Vec::new();
    for &line in lines {
        match hunks.last_mut() {
            Some((_, end)) if *end + 1 == line => *end = line,
            _ => hunks.push((line, line)),
        }
    }
    hunks
}

/// Myers O(ND) diff producing the edit script from `head` to `current`.
fn myers_diff(head: &[&str], current: &[&str]) -> Vec<DiffOp> {
    let n = head.len();
    let m = current.len();
    if n == 0 {
        return vec![DiffOp::Insert; m];
    }
    if m == 0 {
        return vec![DiffOp::Delete; n];
    }
    let max = n + m;
    let mut v: Vec<usize> = vec![0; 2 * max + 1];
    // trace[d] holds the `v` array at the start of processing edit distance d.
    let mut trace: Vec<Vec<usize>> = Vec::new();
    let mut d = 0usize;
    let mut found_d = 0usize;
    loop {
        trace.push(v.clone());
        let mut done = false;
        for k in (-(d as isize)..=(d as isize)).step_by(2) {
            let ki = (k + max as isize) as usize;
            let mut x = if k == -(d as isize) {
                v[ki + 1]
            } else if k == d as isize {
                v[ki - 1] + 1
            } else if v[ki - 1] < v[ki + 1] {
                v[ki + 1]
            } else {
                v[ki - 1] + 1
            };
            let mut y = x as isize - k;
            while x < n && y < m as isize && head[x] == current[y as usize] {
                x += 1;
                y += 1;
            }
            v[ki] = x;
            if x >= n && y >= m as isize {
                done = true;
                break;
            }
        }
        if done {
            found_d = d;
            break;
        }
        d += 1;
        if d > max {
            break;
        }
    }
    let mut ops: Vec<DiffOp> = Vec::new();
    if found_d == 0 {
        return vec![DiffOp::Equal; n];
    }
    let mut x = n;
    let mut y = m;
    let mut d = found_d;
    while x > 0 && y > 0 && head[x - 1] == current[y - 1] {
        ops.push(DiffOp::Equal);
        x -= 1;
        y -= 1;
    }
    while d > 0 {
        let k = x as isize - y as isize;
        let ki = (k + max as isize) as usize;
        let prev = &trace[d];
        let is_insert = if k == -(d as isize) {
            true
        } else if k == d as isize {
            false
        } else {
            prev[ki - 1] < prev[ki + 1]
        };
        if is_insert {
            ops.push(DiffOp::Insert);
            y -= 1;
        } else {
            ops.push(DiffOp::Delete);
            x -= 1;
        }
        while x > 0 && y > 0 && head[x - 1] == current[y - 1] {
            ops.push(DiffOp::Equal);
            x -= 1;
            y -= 1;
        }
        d -= 1;
    }
    ops.reverse();
    ops
}
