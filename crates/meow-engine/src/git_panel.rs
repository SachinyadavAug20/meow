//! Pure-Rust git panel backend for the Source Control sidebar.
//!
//! Shells out to `git` via `std::process::Command` (zero `tokio`/`gpui`/`rmpv`
//!/`nvim`) and parses `git status --porcelain=v1` into staged/unstaged file
//! lists. All functions are side-effecting process calls; callers own
//! scheduling (background thread + 25ms timer drain).

use std::path::Path;

/// A single file entry in the Source Control sidebar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitFileEntry {
    /// Workspace-relative path of the file.
    pub path: String,
    /// One-char git status: `M`/`A`/`D`/`R`/`C`/`U`/`?`.
    pub status: char,
    /// `true` when the change is staged (index), `false` for working-tree only.
    pub staged: bool,
}

/// Snapshot of the working tree git state: branch + staged + unstaged files.
#[derive(Debug, Clone, Default)]
pub struct GitPanelSnapshot {
    /// Current branch name (or short hash for detached HEAD).
    pub branch: String,
    /// Files with staged changes (index != HEAD).
    pub staged: Vec<GitFileEntry>,
    /// Files with unstaged changes (working tree != index).
    pub unstaged: Vec<GitFileEntry>,
}

/// Parse `git status --porcelain=v1` output into (staged, unstaged) lists.
///
/// Porcelain v1 line format: `XY PATH` or `XY \t PATH` (renamed/copied).
/// `XY[0]` = staged status, `XY[1]` = unstaged status; `' '` means clean.
/// A file like `MM` appears in both lists (staged + unstaged changes).
/// Paths are always workspace-relative; a leading `"` is unquoted.
pub fn parse_porcelain_v1(output: &str) -> (Vec<GitFileEntry>, Vec<GitFileEntry>) {
    let mut staged: Vec<GitFileEntry> = Vec::new();
    let mut unstaged: Vec<GitFileEntry> = Vec::new();

    for raw in output.lines() {
        if raw.len() < 3 {
            continue;
        }
        let (xy, rest) = raw.split_at(2);
        let x_chars: Vec<char> = xy.chars().collect();
        let x = x_chars.first().copied().unwrap_or(' ');
        let y = x_chars.get(1).copied().unwrap_or(' ');

        // Rest begins with a space or tab; strip it to get the path.
        let path_part = rest.trim_start();
        if path_part.is_empty() {
            continue;
        }
        // Handle quoted paths (git quotes paths with special chars).
        let path = if path_part.starts_with('"') {
            unquote_git_path(path_part)
        } else {
            path_part.to_string()
        };
        if path.is_empty() {
            continue;
        }

        // Staged side: X is a real staged status (M/A/D/R/C/U), not ' ' or '?'.
        let is_staged_status = matches!(x, 'M' | 'A' | 'D' | 'R' | 'C' | 'U');
        if is_staged_status {
            staged.push(GitFileEntry {
                path: path.clone(),
                status: x,
                staged: true,
            });
        }
        // Unstaged side: Y is a real status (M/A/D/R/C/U/?), not ' '.
        let is_unstaged_status = matches!(y, 'M' | 'A' | 'D' | 'R' | 'C' | 'U' | '?');
        if is_unstaged_status {
            unstaged.push(GitFileEntry {
                path,
                status: y,
                staged: false,
            });
        }
    }

    (staged, unstaged)
}

/// Unquote a git-quoted path (C-style escaping). Returns the input unchanged
/// on any parse failure rather than dropping the file.
fn unquote_git_path(quoted: &str) -> String {
    let mut out = String::new();
    let bytes = quoted.as_bytes();
    // Skip the opening quote.
    let mut i = 1usize;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c == '"' {
            break;
        }
        if c == '\\' && i + 1 < bytes.len() {
            match bytes[i + 1] as char {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                other => out.push(other),
            }
            i += 2;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Run a git command in `root` with the given args, capturing combined stdout.
/// Stderr is discarded (noisy servers / non-git dirs must not break the UI).
pub(crate) fn git_output(root: &Path, args: &[&str]) -> Result<String, String> {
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

/// Fetch the full git panel snapshot: current branch + staged/unstaged files.
///
/// Returns an error (not a panic) when `root` is not a git repo so the UI can
/// render an empty sidebar gracefully.
pub fn fetch_git_snapshot(root: &Path) -> Result<GitPanelSnapshot, String> {
    let branch = git_output(root, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    let porcelain = git_output(root, &["status", "--porcelain=v1"])?;
    let (staged, unstaged) = parse_porcelain_v1(&porcelain);
    Ok(GitPanelSnapshot {
        branch,
        staged,
        unstaged,
    })
}

/// Stage a single file: `git add -- <rel_path>`.
pub fn git_stage_file(root: &Path, rel_path: &str) -> Result<(), String> {
    git_output(root, &["add", "--", rel_path])?;
    Ok(())
}

/// Unstage a single file: `git restore --staged -- <rel_path>` with fallback
/// to `git reset HEAD -- <rel_path>` for older git versions.
pub fn git_unstage_file(root: &Path, rel_path: &str) -> Result<(), String> {
    let result = git_output(root, &["restore", "--staged", "--", rel_path]);
    if result.is_err() {
        // Older git: fall back to `git reset HEAD -- <path>`.
        let _ = git_output(root, &["reset", "HEAD", "--", rel_path]);
    }
    Ok(())
}

/// Discard working-tree changes for a single file: `git restore -- <rel_path>`.
pub fn git_discard_file(root: &Path, rel_path: &str) -> Result<(), String> {
    git_output(root, &["restore", "--", rel_path])?;
    Ok(())
}

/// Get the staged diff, UTF-8-safe truncated to `max_bytes`.
pub fn git_staged_diff_truncated(root: &Path, max_bytes: usize) -> Result<String, String> {
    let diff = git_output(root, &["diff", "--cached"])?;
    if diff.len() <= max_bytes {
        return Ok(diff);
    }
    // Cut on a UTF-8 boundary so we never emit a partial multi-byte char.
    let mut cut = max_bytes;
    while cut > 0 && !diff.is_char_boundary(cut) {
        cut -= 1;
    }
    let truncated = &diff[..cut];
    Ok(format!(
        "{truncated}\n\n… [diff truncated at {max_bytes} bytes]"
    ))
}

/// Commit staged changes locally with `git commit -m <message>`. Never
/// pushes. Rejects blank messages. Returns the short commit summary line.
pub fn git_commit_local(root: &Path, message: &str) -> Result<String, String> {
    if message.trim().is_empty() {
        return Err("commit message must not be blank".to_string());
    }
    let output = git_output(root, &["commit", "-m", message])?;
    // `git commit -m` prints something like:
    //   [main abc1234] commit message
    //   1 file changed, 1 insertion(+)
    // Return the first line as the short summary.
    let summary = output.lines().next().unwrap_or(output.as_str()).to_string();
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_porcelain_v1_staged_and_unstaged() {
        let output = "M  src/lib.rs\n M crates/meow-ui/src/view.rs\nMM crates/meow-engine/src/lib.rs\n?? crates/meow-core/src/new.rs\nD  crates/meow-lsp/src/old.rs\n";
        let (staged, unstaged) = parse_porcelain_v1(output);

        assert_eq!(
            staged,
            vec![
                GitFileEntry {
                    path: "src/lib.rs".to_string(),
                    status: 'M',
                    staged: true,
                },
                GitFileEntry {
                    path: "crates/meow-engine/src/lib.rs".to_string(),
                    status: 'M',
                    staged: true,
                },
                GitFileEntry {
                    path: "crates/meow-lsp/src/old.rs".to_string(),
                    status: 'D',
                    staged: true,
                },
            ]
        );
        assert_eq!(
            unstaged,
            vec![
                GitFileEntry {
                    path: "crates/meow-ui/src/view.rs".to_string(),
                    status: 'M',
                    staged: false,
                },
                GitFileEntry {
                    path: "crates/meow-engine/src/lib.rs".to_string(),
                    status: 'M',
                    staged: false,
                },
                GitFileEntry {
                    path: "crates/meow-core/src/new.rs".to_string(),
                    status: '?',
                    staged: false,
                },
            ]
        );
    }

    #[test]
    fn parse_porcelain_v1_untracked_only() {
        let (staged, unstaged) = parse_porcelain_v1("?? new_file.txt\n");
        assert!(staged.is_empty());
        assert_eq!(unstaged.len(), 1);
        assert_eq!(unstaged[0].status, '?');
        assert!(!unstaged[0].staged);
    }

    #[test]
    fn parse_porcelain_v1_empty() {
        let (staged, unstaged) = parse_porcelain_v1("");
        assert!(staged.is_empty());
        assert!(unstaged.is_empty());
    }

    #[test]
    fn parse_porcelain_v1_preserves_input_order() {
        let (staged, unstaged) = parse_porcelain_v1("M  z.rs\nM  a.rs\n");
        assert_eq!(
            staged.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(),
            vec!["z.rs", "a.rs"]
        );
        assert!(unstaged.is_empty());
    }

    #[test]
    fn git_commit_local_rejects_blank() {
        let err = git_commit_local(std::path::Path::new(""), "   ");
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("blank"));
    }
}
