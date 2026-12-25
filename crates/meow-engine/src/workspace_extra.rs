//! Extra Workspace methods, split out of `workspace.rs` to stay under the
//! 300 LOC cap.

use crate::workspace::Workspace;
use meow_core::{HighlightSpan, Language};

impl Workspace {
    /// Build the file tree and index for the current workspace root.
    pub fn build_file_tree(&mut self) {
        let (file_tree, index) = crate::workspace_tree::build_file_tree(self.root_dir.as_deref());
        self.file_tree = file_tree;
        self.index = index;
    }
    /// Get highlight spans for a line in the active buffer.
    pub fn highlight_line(&self, line: &str) -> Vec<HighlightSpan> {
        let lang = self
            .active_buffer()
            .map(|b| b.language)
            .unwrap_or(Language::PlainText);
        self.highlighter.highlight_line(lang, line)
    }
}
