use std::collections::HashMap;
use std::path::PathBuf;

/// State of a single tracked file in git.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitFileState {
    /// File has modifications (unstaged or staged).
    Modified,
    /// File is untracked.
    Untracked,
    /// File is staged/added.
    Added,
    /// File is deleted.
    Deleted,
}

/// Snapshot of git status for all files in the workspace.
///
/// Keys are absolute paths. Values describe the file's git state.
#[derive(Debug, Clone, Default)]
pub struct GitStatus {
    pub states: HashMap<PathBuf, GitFileState>,
}

impl GitStatus {
    /// Run `git status --porcelain=v1` in `root_dir` and parse the output.
    ///
    /// This is a blocking filesystem operation; callers should run it on
    /// GPUI's background executor to avoid blocking the UI thread.
    pub fn refresh(root_dir: &std::path::Path) -> Self {
        let mut states = HashMap::new();
        let output = std::process::Command::new("git")
            .args(["status", "--porcelain=v1"])
            .current_dir(root_dir)
            .output();

        let Ok(output) = output else {
            return Self { states };
        };
        if !output.status.success() {
            return Self { states };
        }

        let Ok(text) = String::from_utf8(output.stdout) else {
            return Self { states };
        };

        for line in text.lines() {
            // porcelain v1 format: XY <space or tab> path
            // XY: first char = index (staged), second = working tree
            let Some(rest) = line.get(2..) else {
                continue;
            };
            let path = rest.trim_start();
            if path.is_empty() {
                continue;
            }
            let full_path = root_dir.join(path);
            let xy = &line[..2];
            let state = match xy.chars().next() {
                // Staged state takes precedence for display.
                Some('A') | Some('M') | Some('D') | Some('R') | Some('C') => {
                    match xy.chars().nth(1) {
                        // Staged + clean working tree → staged only.
                        Some(' ') => match xy.chars().next() {
                            Some('A') => GitFileState::Added,
                            Some('M') | Some('R') | Some('C') => GitFileState::Modified,
                            Some('D') => GitFileState::Deleted,
                            _ => GitFileState::Modified,
                        },
                        // Working tree has changes too → modified.
                        _ => GitFileState::Modified,
                    }
                }
                None => continue,
                // Not staged: working tree state only.
                Some(' ') => match xy.chars().nth(1) {
                    Some('M') => GitFileState::Modified,
                    Some('D') => GitFileState::Deleted,
                    _ => GitFileState::Modified,
                },
                // Untracked files show as `??`.
                Some('?') => GitFileState::Untracked,
                _ => GitFileState::Modified,
            };
            states.insert(full_path, state);
        }

        Self { states }
    }

    /// Get the git state for a file path, if any.
    pub fn state_for(&self, path: &std::path::Path) -> Option<GitFileState> {
        self.states.get(path).copied()
    }

    /// Returns `true` if any file under `dir` (inclusive) is modified or
    /// untracked, used to tint folder rows.
    pub fn has_dirty_descendant(&self, dir: &std::path::Path) -> bool {
        self.states.iter().any(|(p, s)| {
            p.starts_with(dir) && matches!(s, GitFileState::Modified | GitFileState::Untracked)
        })
    }
}
