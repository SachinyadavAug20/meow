//! Safe structured edit model for model-proposed code changes.
//!
//! A `ProposedEdit` is a search/replace hunk: `old_text` is located in the
//! target file and replaced with `new_text`. Nothing is applied until the user
//! clicks [Apply], at which point the edit is pushed onto the buffer's undo
//! stack so `Ctrl+Z` reverts it in a single step.

use serde::{Deserialize, Serialize};

/// A single proposed edit: replace `old_text` with `new_text` in `path`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedEdit {
    pub path: String,
    pub old_text: String,
    pub new_text: String,
}

/// Result of attempting to apply a proposed edit to a buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyResult {
    /// The edit was applied cleanly (exactly one match of `old_text`).
    Applied,
    /// `old_text` was not found in the buffer — nothing changed.
    NotFound,
    /// `old_text` matched multiple times — ambiguous, refused to apply.
    Ambiguous(usize),
}

impl ProposedEdit {
    /// Apply this edit to `content`, returning the new content and an
    /// [`ApplyResult`]. Does not touch the buffer itself; the caller writes
    /// back to the buffer and pushes an undo step.
    pub fn apply_to(&self, content: &str) -> (String, ApplyResult) {
        let matches = content.match_indices(&self.old_text).count();
        match matches {
            0 => (content.to_string(), ApplyResult::NotFound),
            1 => {
                let new = content.replacen(&self.old_text, &self.new_text, 1);
                (new, ApplyResult::Applied)
            }
            n => (content.to_string(), ApplyResult::Ambiguous(n)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_to_replaces_single_match() {
        let edit = ProposedEdit {
            path: "src/lib.rs".into(),
            old_text: "foo()".into(),
            new_text: "bar()".into(),
        };
        let (out, res) = edit.apply_to("fn main() { foo() }\n");
        assert_eq!(res, ApplyResult::Applied);
        assert_eq!(out, "fn main() { bar() }\n");
    }

    #[test]
    fn apply_to_rejects_ambiguous_matches() {
        let edit = ProposedEdit {
            path: "src/lib.rs".into(),
            old_text: "x".into(),
            new_text: "y".into(),
        };
        let (out, res) = edit.apply_to("x x x");
        assert_eq!(res, ApplyResult::Ambiguous(3));
        assert_eq!(out, "x x x");
    }

    #[test]
    fn apply_to_returns_not_found_when_absent() {
        let edit = ProposedEdit {
            path: "src/lib.rs".into(),
            old_text: "nope".into(),
            new_text: "yes".into(),
        };
        let (out, res) = edit.apply_to("nothing here");
        assert_eq!(res, ApplyResult::NotFound);
        assert_eq!(out, "nothing here");
    }
}
