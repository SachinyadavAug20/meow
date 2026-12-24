//! Pure-Rust git branch and stash backend for `meow-engine`.
//!
//! Zero dependencies beyond `std`. Runs `git branch`, `git checkout`, `git
//! stash`, `git stash pop` against the workspace root. Never runs `git push`.

use std::path::Path;

/// One local git branch entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitBranchEntry {
    /// Branch short name (e.g. `main`, `feature/login`).
    pub name: String,
    /// Whether this is the currently checked-out branch.
    pub is_current: bool,
}

/// Parse `git branch --format=%(refname:short)|%(HEAD)` output.
///
/// Lines look like `main|*` or `feature/login| `. The current branch is
/// sorted first, then remaining branches alphabetically.
pub fn parse_branch_list(output: &str) -> Vec<GitBranchEntry> {
    let mut current: Vec<GitBranchEntry> = Vec::new();
    let mut others: Vec<GitBranchEntry> = Vec::new();

    for line in output.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (name, head) = line.split_once('|').unwrap_or((line, ""));
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        // Skip detached HEAD entries like "(HEAD detached at abc123)".
        if name.starts_with("(HEAD detached") {
            continue;
        }
        let entry = GitBranchEntry {
            name: name.to_string(),
            is_current: head.trim() == "*",
        };
        if entry.is_current {
            current.push(entry);
        } else {
            others.push(entry);
        }
    }

    others.sort_by(|a, b| a.name.cmp(&b.name));
    current.extend(others);
    current
}

/// List local branches in the git repo at `root`.
pub fn list_local_branches(root: &Path) -> Result<Vec<GitBranchEntry>, String> {
    let output = std::process::Command::new("git")
        .args(["branch", "--format=%(refname:short)|%(HEAD)"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("failed to run git branch: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(format!("git branch failed: {err}"));
    }
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    Ok(parse_branch_list(&text))
}

/// Checkout `branch` in the git repo at `root`.
///
/// Rejects branch names starting with `-` or containing whitespace to avoid
/// flag injection. Runs `git checkout <branch>` locally (never `git push`).
pub fn checkout_branch(root: &Path, branch: &str) -> Result<String, String> {
    if branch.starts_with('-') || branch.contains(char::is_whitespace) {
        return Err(format!("unsafe branch name: {branch}"));
    }
    if branch.is_empty() {
        return Err("empty branch name".to_string());
    }
    let output = std::process::Command::new("git")
        .args(["checkout", branch])
        .current_dir(root)
        .output()
        .map_err(|e| format!("failed to run git checkout: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(format!("git checkout failed: {err}"));
    }
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    if stdout.trim().is_empty() {
        Ok(format!("Switched to branch {branch}"))
    } else {
        Ok(stdout.trim().to_string())
    }
}

/// Stash changes (optionally with a message) in the git repo at `root`.
pub fn git_stash_push(root: &Path, message: Option<&str>) -> Result<String, String> {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("stash").arg("push");
    if let Some(msg) = message {
        cmd.arg("-m").arg(msg);
    }
    let output = cmd
        .current_dir(root)
        .output()
        .map_err(|e| format!("failed to run git stash: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(format!("git stash failed: {err}"));
    }
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    if stdout.trim().is_empty() {
        Ok("Changes stashed".to_string())
    } else {
        Ok(stdout.trim().to_string())
    }
}

/// Pop the most recent stash in the git repo at `root`.
pub fn git_stash_pop(root: &Path) -> Result<String, String> {
    let output = std::process::Command::new("git")
        .args(["stash", "pop"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("failed to run git stash pop: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(format!("git stash pop failed: {err}"));
    }
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    if stdout.trim().is_empty() {
        Ok("Stash popped".to_string())
    } else {
        Ok(stdout.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_branch_list_sorts_current_first() {
        let output = "feature/b| \ndevelop| \nmain|*\n";
        let branches = parse_branch_list(output);
        assert_eq!(branches.len(), 3);
        assert!(branches[0].is_current);
        assert_eq!(branches[0].name, "main");
        assert_eq!(branches[1].name, "develop");
        assert_eq!(branches[2].name, "feature/b");
    }

    #[test]
    fn parse_branch_list_empty() {
        let branches = parse_branch_list("");
        assert!(branches.is_empty());
    }

    #[test]
    fn checkout_branch_rejects_unsafe_names() {
        assert!(checkout_branch(std::path::Path::new("."), "-rf").is_err());
        assert!(checkout_branch(std::path::Path::new("."), "bad branch").is_err());
        assert!(checkout_branch(std::path::Path::new("."), "").is_err());
    }
}
