//! Text-document request methods (`hover`, `definition`, `completion`,
//! `signatureHelp`, `documentFormatting`).

use std::path::Path;

use crate::client::PendingKind;
use crate::registry::path_to_file_uri;
use lsp_types::request::{
    Completion, Formatting, GotoDefinition as Definition, HoverRequest as Hover, InlayHintRequest,
    Rename, Request, SignatureHelpRequest as SignatureHelp,
};

/// Convert a Rust `char` column to a UTF-16 LSP column for the given line.
pub(crate) fn char_col_to_utf16(line_text: &str, char_col: u32) -> u32 {
    line_text
        .chars()
        .take(char_col as usize)
        .map(|c| c.len_utf16() as u32)
        .sum()
}

impl super::LspClient {
    pub fn request_hover(&mut self, path: &Path, line: u32, char_col: u32, line_text: &str) -> u64 {
        let id = self.next_id();
        self.pending
            .lock()
            .unwrap()
            .insert(id, (PendingKind::Hover, path.to_path_buf()));
        let (lsp_line, lsp_col) = (line, char_col_to_utf16(line_text, char_col));
        self.transport
            .sender
            .send(serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": Hover::METHOD,
                "params": {
                    "textDocument": { "uri": path_to_file_uri(path) },
                    "position": { "line": lsp_line, "character": lsp_col },
                },
            }))
            .ok();
        id
    }

    pub fn request_definition(
        &mut self,
        path: &Path,
        line: u32,
        char_col: u32,
        line_text: &str,
    ) -> u64 {
        let id = self.next_id();
        self.pending
            .lock()
            .unwrap()
            .insert(id, (PendingKind::Definition, path.to_path_buf()));
        let (lsp_line, lsp_col) = (line, char_col_to_utf16(line_text, char_col));
        self.transport
            .sender
            .send(serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": Definition::METHOD,
                "params": {
                    "textDocument": { "uri": path_to_file_uri(path) },
                    "position": { "line": lsp_line, "character": lsp_col },
                },
            }))
            .ok();
        id
    }

    pub fn request_completion(
        &mut self,
        path: &Path,
        line: u32,
        char_col: u32,
        line_text: &str,
    ) -> u64 {
        let id = self.next_id();
        self.pending
            .lock()
            .unwrap()
            .insert(id, (PendingKind::Completion, path.to_path_buf()));
        let (lsp_line, lsp_col) = (line, char_col_to_utf16(line_text, char_col));
        self.transport
            .sender
            .send(serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": Completion::METHOD,
                "params": {
                    "textDocument": { "uri": path_to_file_uri(path) },
                    "position": { "line": lsp_line, "character": lsp_col },
                    "context": { "triggerKind": 1 },
                },
            }))
            .ok();
        id
    }

    pub fn request_signature_help(
        &mut self,
        path: &Path,
        line: u32,
        char_col: u32,
        line_text: &str,
    ) -> u64 {
        let id = self.next_id();
        self.pending
            .lock()
            .unwrap()
            .insert(id, (PendingKind::SignatureHelp, path.to_path_buf()));
        let (lsp_line, lsp_col) = (line, char_col_to_utf16(line_text, char_col));
        self.transport
            .sender
            .send(serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": SignatureHelp::METHOD,
                "params": {
                    "textDocument": { "uri": path_to_file_uri(path) },
                    "position": { "line": lsp_line, "character": lsp_col },
                },
            }))
            .ok();
        id
    }

    pub fn request_formatting(&mut self, path: &Path) -> u64 {
        let id = self.next_id();
        self.pending
            .lock()
            .unwrap()
            .insert(id, (PendingKind::Formatting, path.to_path_buf()));
        self.transport
            .sender
            .send(serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": Formatting::METHOD,
                "params": {
                    "textDocument": { "uri": path_to_file_uri(path) },
                    "options": { "tabSize": 4, "insertSpaces": true },
                },
            }))
            .ok();
        id
    }

    /// Request inlay hints for `path` (textDocument/inlayHint). Gracefully
    /// no-ops when the server did not advertise `inlayHintProvider`; callers
    /// should check capabilities first.
    pub fn request_inlay_hints(
        &mut self,
        path: &Path,
        start_line: u32,
        start_col: u32,
        end_line: u32,
        end_col: u32,
    ) -> u64 {
        let id = self.next_id();
        self.pending
            .lock()
            .unwrap()
            .insert(id, (PendingKind::InlayHint, path.to_path_buf()));
        self.transport
            .sender
            .send(serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": InlayHintRequest::METHOD,
                "params": {
                    "textDocument": { "uri": path_to_file_uri(path) },
                    "range": {
                        "start": { "line": start_line, "character": start_col },
                        "end": { "line": end_line, "character": end_col },
                    },
                },
            }))
            .ok();
        id
    }

    pub fn request_rename(
        &mut self,
        path: &Path,
        line: u32,
        char_col: u32,
        line_text: &str,
        new_name: &str,
    ) -> u64 {
        let id = self.next_id();
        self.pending
            .lock()
            .unwrap()
            .insert(id, (PendingKind::Rename, path.to_path_buf()));
        let (lsp_line, lsp_col) = (line, char_col_to_utf16(line_text, char_col));
        self.transport
            .sender
            .send(serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": Rename::METHOD,
                "params": {
                    "textDocument": { "uri": path_to_file_uri(path) },
                    "position": { "line": lsp_line, "character": lsp_col },
                    "newName": new_name,
                },
            }))
            .ok();
        id
    }
}
