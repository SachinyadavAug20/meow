//! Diff helpers for the Source Control sidebar.
//!
//! Extracted from `git_panel.rs` to keep that file under the 300 LOC cap.

use std::path::Path;

/// Discard working-tree changes for a single file: `git restore -- <rel_path>`.
pub fn git_discard_file(root: &Path, rel_path: &str) -> Result<(), String> {
    crate::git_panel::git_output(root, &["restore", "--", rel_path])?;
    Ok(())
}

/// Unified diff for a single file. When `staged` is true shows the staged
/// diff (`git diff --cached -- <path>`), otherwise the working-tree diff
/// (`git diff -- <path>`).
pub fn git_file_diff(root: &Path, rel_path: &str, staged: bool) -> Result<String, String> {
    if staged {
        crate::git_panel::git_output(root, &["diff", "--cached", "--", rel_path])
    } else {
        crate::git_panel::git_output(root, &["diff", "--", rel_path])
    }
}

/// Produce a unified diff between `old` and `new` text, labeled with
/// `old_label`/`new_label`. Returns an empty string when the texts are
/// identical. UTF-8 safe and never panics.
pub fn unified_diff_text(old: &str, new: &str, old_label: &str, new_label: &str) -> String {
    if old == new {
        return String::new();
    }
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();
    let mut out = String::new();
    out.push_str(&format!("diff --git a/{old_label} b/{new_label}\n"));
    out.push_str(&format!("--- a/{old_label}\n"));
    out.push_str(&format!("+++ b/{new_label}\n"));

    // Common prefix.
    let mut prefix = 0usize;
    while prefix < old_lines.len()
        && prefix < new_lines.len()
        && old_lines[prefix] == new_lines[prefix]
    {
        prefix += 1;
    }
    // Common suffix (without overlapping the prefix).
    let mut suffix = 0usize;
    while suffix < old_lines.len() - prefix
        && suffix < new_lines.len() - prefix
        && old_lines[old_lines.len() - 1 - suffix] == new_lines[new_lines.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let old_start = prefix + 1;
    let old_count = old_lines.len() - prefix - suffix;
    let new_start = prefix + 1;
    let new_count = new_lines.len() - prefix - suffix;
    out.push_str(&format!(
        "@@ -{old_start},{old_count} +{new_start},{new_count} @@\n"
    ));
    for line in &old_lines[prefix..old_lines.len() - suffix] {
        out.push('-');
        out.push_str(line);
        out.push('\n');
    }
    for line in &new_lines[prefix..new_lines.len() - suffix] {
        out.push('+');
        out.push_str(line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_text_yields_empty() {
        assert!(unified_diff_text("hello\nworld\n", "hello\nworld\n", "a", "b").is_empty());
    }

    #[test]
    fn single_line_change() {
        let diff = unified_diff_text("foo\nbar\nbaz\n", "foo\nBAR\nbaz\n", "a.rs", "b.rs");
        assert!(diff.contains("-bar"));
        assert!(diff.contains("+BAR"));
        assert!(diff.contains("diff --git a/a.rs b/b.rs"));
        assert!(diff.contains("@@ -2,1 +2,1 @@"));
    }

    #[test]
    fn insertion_and_deletion() {
        let diff = unified_diff_text("a\nb\nc\n", "a\nx\ny\nc\n", "a", "b");
        assert!(diff.contains("-b"));
        assert!(diff.contains("+x"));
        assert!(diff.contains("+y"));
    }

    #[test]
    fn utf8_safe() {
        let diff = unified_diff_text("héllo\nwörld\n", "héllo\nWÖRLD\n", "a", "b");
        assert!(diff.contains("-wörld"));
        assert!(diff.contains("+WÖRLD"));
    }
}
