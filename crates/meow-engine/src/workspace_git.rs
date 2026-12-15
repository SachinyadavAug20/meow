use crate::workspace::Workspace;

impl Workspace {
    /// Read the current git branch name once from `.git/HEAD` (no shelling out
    /// to `git`). Handles both symbolic refs (`ref: refs/heads/main`) and
    /// detached HEAD (short hash). Cheap: a single small file read.
    pub fn read_git_branch(&mut self) {
        let Some(root) = &self.root_dir else {
            return;
        };
        let head = root.join(".git").join("HEAD");
        let Ok(content) = std::fs::read_to_string(&head) else {
            return;
        };
        let content = content.trim();
        if let Some(rest) = content.strip_prefix("ref: ") {
            let ref_path = rest.strip_prefix("refs/").unwrap_or(rest);
            let ref_file = root.join(".git").join(ref_path);
            if let Ok(branch) = std::fs::read_to_string(&ref_file) {
                let branch = branch.trim();
                if !branch.is_empty() {
                    self.git_branch = Some(branch.to_string());
                    return;
                }
            }
            // Fall back to the last component of the ref name.
            if let Some(branch) = rest.rsplit('/').next()
                && !branch.is_empty()
            {
                self.git_branch = Some(branch.to_string());
            }
        } else if !content.is_empty() {
            // Detached HEAD: show a short hash.
            self.git_branch = Some(content.get(..7).unwrap_or(content).to_string());
        }
    }
}
