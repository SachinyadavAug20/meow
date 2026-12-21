//! Document notification methods (`didOpen`, `didChange`, `didSave`, `didClose`).
//! Kept separate from `client.rs` to stay under the 300 LOC cap.

use std::path::Path;
use std::sync::atomic::Ordering;

use lsp_types::notification::{
    DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, DidSaveTextDocument,
    Notification,
};

use crate::client::LspClient;
use crate::registry::path_to_file_uri;

impl LspClient {
    /// Send `textDocument/didOpen` (queued before `initialized` completes).
    pub fn did_open(&self, path: &Path, language_id: &str, text: &str, version: i32) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": DidOpenTextDocument::METHOD,
            "params": {
                "textDocument": {
                    "uri": path_to_file_uri(path),
                    "languageId": language_id,
                    "version": version,
                    "text": text,
                },
            },
        });
        if self.initialized.load(Ordering::Relaxed) {
            let _ = self.transport.sender.send(msg);
        } else {
            self.push_pending(msg);
        }
    }

    /// Send `textDocument/didChange` (queued before `initialized` completes).
    pub fn did_change(&self, path: &Path, text: &str, version: i32) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": DidChangeTextDocument::METHOD,
            "params": {
                "textDocument": { "uri": path_to_file_uri(path), "version": version },
                "contentChanges": [{ "text": text }],
            },
        });
        if self.initialized.load(Ordering::Relaxed) {
            let _ = self.transport.sender.send(msg);
        } else {
            self.push_pending(msg);
        }
    }

    /// Send `textDocument/didSave` (queued before `initialized` completes).
    pub fn did_save(&self, path: &Path) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": DidSaveTextDocument::METHOD,
            "params": { "textDocument": { "uri": path_to_file_uri(path) } },
        });
        if self.initialized.load(Ordering::Relaxed) {
            let _ = self.transport.sender.send(msg);
        } else {
            self.push_pending(msg);
        }
    }

    /// Send `textDocument/didClose` (queued before `initialized` completes).
    pub fn did_close(&self, path: &Path) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": DidCloseTextDocument::METHOD,
            "params": { "textDocument": { "uri": path_to_file_uri(path) } },
        });
        if self.initialized.load(Ordering::Relaxed) {
            let _ = self.transport.sender.send(msg);
        } else {
            self.push_pending(msg);
        }
    }
}
