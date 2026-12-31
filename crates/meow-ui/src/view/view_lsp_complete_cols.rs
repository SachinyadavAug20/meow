//! Column conversion and workspace-edit helpers for LSP completion.
//!
//! Extracted from `view_lsp_complete.rs` to stay under the LOC cap.

use crate::view::EditorView;
use meow_engine::completion_state::TextEdit;
use meow_lsp::types::LspTextEdit;
use std::collections::HashMap;
use std::path::PathBuf;

/// Convert a UTF-16 LSP column to a Rust `char` column for the given line.
pub(crate) fn utf16_to_char_col(line_text: &str, utf16_col: u32) -> usize {
    let mut units = 0u32;
    for (i, c) in line_text.chars().enumerate() {
        if units >= utf16_col {
            return i;
        }
        units += c.len_utf16() as u32;
    }
    line_text.chars().count()
}

/// Apply an LSP `WorkspaceEdit` (rename result) to open buffers.
pub(crate) fn apply_workspace_edit(
    view: &mut EditorView,
    changes: HashMap<PathBuf, Vec<LspTextEdit>>,
) {
    for (path, edits) in changes {
        let Some(buf) = view
            .session
            .workspace
            .buffers
            .iter_mut()
            .find(|b| b.path.as_ref() == Some(&path))
        else {
            continue;
        };
        let text_edits: Vec<TextEdit> = edits
            .into_iter()
            .map(|e| {
                let start = utf16_to_char_col(
                    &buf.line_str(e.range.start.line as usize)
                        .unwrap_or_default(),
                    e.range.start.col,
                );
                let end = utf16_to_char_col(
                    &buf.line_str(e.range.end.line as usize).unwrap_or_default(),
                    e.range.end.col,
                );
                TextEdit {
                    start_line: e.range.start.line as usize,
                    start_char: start,
                    end_line: e.range.end.line as usize,
                    end_char: end,
                    new_text: e.new_text,
                }
            })
            .collect();
        meow_engine::completion_state::apply_text_edits(buf, text_edits);
    }
}
