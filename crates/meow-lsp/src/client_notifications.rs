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
    /// Atomically send `msg` if initialized, or queue into `pending_notifications`
    /// under the mutex so notifications can never slip into a lost gap.
    fn send_or_queue(&self, msg: serde_json::Value) {
        let mut guard = self
            .pending_notifications
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if self.initialized.load(Ordering::Acquire) {
            drop(guard);
            let _ = self.transport.sender.send(msg);
        } else {
            guard.push(msg);
        }
    }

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
        self.send_or_queue(msg);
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
        self.send_or_queue(msg);
    }

    /// Send `textDocument/didSave` (queued before `initialized` completes).
    pub fn did_save(&self, path: &Path) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": DidSaveTextDocument::METHOD,
            "params": { "textDocument": { "uri": path_to_file_uri(path) } },
        });
        self.send_or_queue(msg);
    }

    /// Send `textDocument/didClose` (queued before `initialized` completes).
    pub fn did_close(&self, path: &Path) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": DidCloseTextDocument::METHOD,
            "params": { "textDocument": { "uri": path_to_file_uri(path) } },
        });
        self.send_or_queue(msg);
    }
}
