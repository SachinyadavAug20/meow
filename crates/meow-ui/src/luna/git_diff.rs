//! Working-tree git diff capture for the Luna `/diff` slash command.
//!
//! Runs `git diff HEAD` (falling back to unstaged `git diff` on unborn HEAD),
//! caps the output at a bounded number of lines, and never errors when there is
//! no diff or the directory is not a git repo.

use crate::view::EditorView;

/// Max diff lines attached to a `/diff` context pill.
const DIFF_MAX_LINES: usize = 300;

/// Capture `git diff HEAD` (falling back to unstaged `git diff` on unborn
/// HEAD), capped at `DIFF_MAX_LINES` lines. Returns an empty string when there
/// is no diff or the current directory is not a git repo (never errors).
pub(crate) fn git_working_tree_diff(view: &EditorView) -> String {
    let Some(root) = view.session.workspace.root_dir.as_deref() else {
        return String::new();
    };
    let output = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .unwrap_or_default()
    };
    let mut diff = output(&["diff", "HEAD"]);
    if diff.trim().is_empty() {
        diff = output(&["diff"]);
    }
    cap_diff_lines(&diff)
}

/// Cap `diff` at `DIFF_MAX_LINES` lines, appending a truncation marker when cut.
pub(crate) fn cap_diff_lines(diff: &str) -> String {
    let lines: Vec<&str> = diff.lines().collect();
    if lines.len() <= DIFF_MAX_LINES {
        return diff.to_string();
    }
    let mut out = String::new();
    for line in &lines[..DIFF_MAX_LINES] {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(line);
    }
    out.push_str("\n... [truncated]");
    out
}

/// Capture `git diff --cached` (falling back to unstaged `git diff`), truncated
/// to `DIFF_MAX_BYTES` bytes. Used by `/review`.
pub(crate) fn git_diff(view: &EditorView) -> String {
    const DIFF_MAX_BYTES: usize = 6_000;
    let Some(root) = view.session.workspace.root_dir.as_deref() else {
        return String::new();
    };
    let output = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .unwrap_or_default()
    };
    let mut diff = output(&["diff", "--cached"]);
    if diff.trim().is_empty() {
        diff = output(&["diff"]);
    }
    if diff.len() > DIFF_MAX_BYTES {
        diff.truncate(DIFF_MAX_BYTES);
        while !diff.is_char_boundary(diff.len()) {
            diff.pop();
        }
        diff.push_str("\n…[truncated]…");
    }
    diff
}
