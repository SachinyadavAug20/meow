//! IntelliSense triggering: completion, signature help, rename and format.
//!
//! Drives LSP requests (with an instant zero-LSP local buffer-word fallback)
//! and populates the engine-owned [`CompletionState`] that the UI renders.
//! `meow-core`/`meow-engine` stay pure: this is the only UI file that issues
//! `meow-lsp` requests for IntelliSense.
use crate::view::EditorView;
use crate::view_lsp::{buffer_full_text, language_id_string};
use gpui::Context;
use meow_engine::completion_state::{self, EngineCompletionItem, TextEdit};
use meow_engine::lsp_state::CompletionKind as EngineCompletionKind;
use meow_lsp::types::*;
use std::collections::HashMap;
use std::path::PathBuf;
impl EditorView {
    /// Trigger completion at the cursor (manual `Ctrl+Space` or auto-trigger).
    /// Always populates the local fallback first (instant), then sends the LSP
    /// request which may overwrite with server results.
    pub(crate) fn request_completion_at_cursor(&mut self, _cx: &mut Context<Self>) {
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let Some(path) = buf.path.clone() else {
            return;
        };
        let language_id = language_id_string(buf.language);
        if language_id.is_empty() {
            return;
        }
        let pos = buf.cursor_position();
        let line_text = buf.line_str(pos.line).unwrap_or_default();
        // Instant zero-LSP fallback from open buffers.
        self.populate_completion_local(pos.line, pos.col, &line_text);
        // LSP request (overwrites when a server is installed and returns items).
        let _ = self.lsp.request_completion(
            &path,
            &language_id,
            pos.line as u32,
            pos.col as u32,
            &line_text,
        );
    }
    /// Populate the completion popup from the local buffer-word fallback
    /// across all open buffers.
    pub(crate) fn populate_completion_local(
        &mut self,
        anchor_line: usize,
        start_col: usize,
        line_text: &str,
    ) {
        let mut texts: Vec<String> = Vec::new();
        for buf in &self.session.workspace.buffers {
            let t = buffer_full_text(buf);
            if !t.is_empty() {
                texts.push(t);
            }
        }
        let primary = texts.into_iter().next().unwrap_or_default();
        let items =
            meow_lsp::local_complete::extract_buffer_words(&primary, anchor_line, start_col, &[])
                .into_iter()
                .map(|it| EngineCompletionItem {
                    label: it.label,
                    detail: it.detail,
                    documentation: it.documentation,
                    insert_text: it.insert_text,
                    kind: match it.kind {
                        meow_lsp::types::CompletionKind::Function => EngineCompletionKind::Function,
                        meow_lsp::types::CompletionKind::Method => EngineCompletionKind::Method,
                        meow_lsp::types::CompletionKind::Struct => EngineCompletionKind::Struct,
                        meow_lsp::types::CompletionKind::Enum => EngineCompletionKind::Enum,
                        meow_lsp::types::CompletionKind::Variable => EngineCompletionKind::Variable,
                        meow_lsp::types::CompletionKind::Field => EngineCompletionKind::Field,
                        meow_lsp::types::CompletionKind::Keyword => EngineCompletionKind::Keyword,
                        meow_lsp::types::CompletionKind::Module => EngineCompletionKind::Module,
                        meow_lsp::types::CompletionKind::Snippet => EngineCompletionKind::Snippet,
                        meow_lsp::types::CompletionKind::Text => EngineCompletionKind::Text,
                        meow_lsp::types::CompletionKind::Other => EngineCompletionKind::Other,
                    },
                    is_snippet: it.is_snippet,
                })
                .collect();
        let prefix = current_token(line_text, start_col);
        self.session
            .completion_state
            .completion
            .open(anchor_line, start_col, prefix, items, false);
    }
    /// Accept the selected completion: apply `start_col..cur_col` replacement
    /// as one atomic undo group and dismiss the popup.
    pub(crate) fn accept_completion(&mut self, cx: &mut Context<Self>, cur_col: usize) {
        let Some((start_col, insert_text)) =
            self.session.completion_state.completion.accept_selected()
        else {
            return;
        };
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return;
        };
        let (cur_pos, end_col) = (buf.cursor_position(), cur_col);
        let edits = vec![TextEdit {
            start_line: cur_pos.line,
            start_char: start_col,
            end_line: cur_pos.line,
            end_char: end_col,
            new_text: insert_text,
        }];
        completion_state::apply_text_edits(buf, edits);
        self.session.completion_state.completion.dismiss();
        cx.notify();
    }
    /// Request signature help at the cursor (triggered by `(` / `,`).
    pub(crate) fn request_signature_at_cursor(&mut self, _cx: &mut Context<Self>) {
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let Some(path) = buf.path.clone() else {
            return;
        };
        let language_id = language_id_string(buf.language);
        if language_id.is_empty() {
            return;
        }
        let pos = buf.cursor_position();
        let line_text = buf.line_str(pos.line).unwrap_or_default();
        let _ = self.lsp.request_signature_help(
            &path,
            &language_id,
            pos.line as u32,
            pos.col as u32,
            &line_text,
        );
    }
    /// Request document formatting (`:Format` / Code: Format Document).
    pub(crate) fn request_format(&mut self, _cx: &mut Context<Self>) {
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let Some(path) = buf.path.clone() else {
            return;
        };
        let language_id = language_id_string(buf.language);
        if language_id.is_empty() {
            return;
        }
        let _ = self.lsp.request_formatting(&path, &language_id);
    }
    /// Populate the completion popup from an LSP `Completion` response, using
    /// the current cursor as the anchor.
    pub(crate) fn populate_completion_from_lsp(&mut self, items: Vec<LspCompletionItem>) {
        if let Some(buf) = self.session.workspace.active_buffer() {
            let pos = buf.cursor_position();
            let line_text = buf.line_str(pos.line).unwrap_or_default();
            let start_col = current_token_start(&line_text, pos.col);
            let prefix = line_text
                .chars()
                .skip(start_col)
                .take(pos.col - start_col)
                .collect();
            let engine_items: Vec<EngineCompletionItem> = items
                .into_iter()
                .map(|it| EngineCompletionItem {
                    label: it.label,
                    detail: it.detail,
                    documentation: it.documentation,
                    insert_text: it.insert_text,
                    kind: match it.kind {
                        meow_lsp::types::CompletionKind::Function => EngineCompletionKind::Function,
                        meow_lsp::types::CompletionKind::Method => EngineCompletionKind::Method,
                        meow_lsp::types::CompletionKind::Struct => EngineCompletionKind::Struct,
                        meow_lsp::types::CompletionKind::Enum => EngineCompletionKind::Enum,
                        meow_lsp::types::CompletionKind::Variable => EngineCompletionKind::Variable,
                        meow_lsp::types::CompletionKind::Field => EngineCompletionKind::Field,
                        meow_lsp::types::CompletionKind::Keyword => EngineCompletionKind::Keyword,
                        meow_lsp::types::CompletionKind::Module => EngineCompletionKind::Module,
                        meow_lsp::types::CompletionKind::Snippet => EngineCompletionKind::Snippet,
                        meow_lsp::types::CompletionKind::Text => EngineCompletionKind::Text,
                        meow_lsp::types::CompletionKind::Other => EngineCompletionKind::Other,
                    },
                    is_snippet: it.is_snippet,
                })
                .collect();
            self.session.completion_state.completion.open(
                pos.line,
                start_col,
                prefix,
                engine_items,
                true,
            );
        }
    }
    /// Confirm the rename dialog: request the LSP rename and apply the returned
    /// workspace edit across open buffers as one atomic undo group per file.
    pub(crate) fn confirm_rename(&mut self, cx: &mut Context<Self>, new_name: String) {
        let Some(buf) = self.session.workspace.active_buffer() else {
            return;
        };
        let Some(path) = buf.path.clone() else {
            return;
        };
        let language_id = language_id_string(buf.language);
        if language_id.is_empty() {
            return;
        }
        let pos = buf.cursor_position();
        let line_text = buf.line_str(pos.line).unwrap_or_default();
        let _ = self.lsp.request_rename(
            &path,
            &language_id,
            pos.line as u32,
            pos.col as u32,
            &line_text,
            &new_name,
        );
        self.session.completion_state.rename.dismiss();
        cx.notify();
    }
    /// Apply an LSP `WorkspaceEdit` (rename result) to open buffers.
    pub(crate) fn apply_workspace_edit(&mut self, changes: HashMap<PathBuf, Vec<LspTextEdit>>) {
        for (path, edits) in changes {
            let Some(buf) = self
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
            completion_state::apply_text_edits(buf, text_edits);
        }
    }
}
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
/// Current identifier token under `start_col` (char column) of `line_text`.
fn current_token(line_text: &str, start_col: usize) -> String {
    let mut col = start_col.min(line_text.chars().count());
    while col > 0 {
        let ch = line_text.chars().nth(col - 1).unwrap();
        if ch.is_alphanumeric() || ch == '_' {
            col -= 1;
        } else {
            break;
        }
    }
    let mut end = col;
    while end < line_text.chars().count() {
        let ch = line_text.chars().nth(end).unwrap();
        if ch.is_alphanumeric() || ch == '_' {
            end += 1;
        } else {
            break;
        }
    }
    line_text.chars().skip(col).take(end - col).collect()
}
/// Character column where the identifier under `char_col` starts.
fn current_token_start(line_text: &str, char_col: usize) -> usize {
    let mut col = char_col.min(line_text.chars().count());
    while col > 0 {
        let ch = line_text.chars().nth(col - 1).unwrap();
        if ch.is_alphanumeric() || ch == '_' {
            col -= 1;
        } else {
            break;
        }
    }
    col
}
