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
