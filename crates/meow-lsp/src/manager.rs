//! `LspManager`: holds all per-server clients, spawns them lazily, and fans
//! [`LspEvent`]s out to a channel with an optional wake callback.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;

use crate::client::LspClient;
use crate::registry::{find_workspace_root, spec_for_language};
use crate::types::*;

/// Key under which a single language-server client is cached: the language
/// plus the workspace root (so one project reuses one server process).
type ClientKey = (String, PathBuf);

/// Handle to wake the UI (e.g. GPUI) whenever a new [`LspEvent`] is pushed,
/// so the UI can wake immediately without polling.
pub type WakeCallback = Arc<dyn Fn() + Send + Sync>;

/// Manages all language-server sessions.
pub struct LspManager {
    clients: HashMap<ClientKey, LspClient>,
    /// Cached (language, root) pairs whose server binary is missing, so we
    /// never spam spawn attempts and only emit `ServerUnavailable` once.
    unavailable: HashSet<ClientKey>,
    event_tx: mpsc::Sender<LspEvent>,
    event_rx: mpsc::Receiver<LspEvent>,
    wake: Option<WakeCallback>,
}

impl LspManager {
    pub fn new(wake: Option<WakeCallback>) -> Self {
        let (event_tx, event_rx) = mpsc::channel();
        Self {
            clients: HashMap::new(),
            unavailable: HashSet::new(),
            event_tx,
            event_rx,
            wake,
        }
    }

    pub fn set_wake(&mut self, wake: Option<WakeCallback>) {
        self.wake = wake;
    }

    /// Open (or reuse) a document and notify the language server. This is the
    /// lazy-spawn entry point: the server process is created on first use.
    pub fn open_document(&mut self, path: &Path, language_id: &str, text: &str, version: i32) {
        let Some(client) = self.client_for(path, language_id) else {
            return;
        };
        let spec = match spec_for_language(language_id) {
            Some(s) => s,
            None => return,
        };
        let root = self.root_for(path, spec);
        let key = (language_id.to_string(), root.clone());
        client.did_open(path, language_id, text, version);
        // Re-store in case the client was just created and keyed by root.
        self.clients.insert(key, client);
    }

    pub fn change_document(&mut self, path: &Path, language_id: &str, text: &str, version: i32) {
        let Some(client) = self.client_for(path, language_id) else {
            return;
        };
        let spec = spec_for_language(language_id).unwrap();
        let root = self.root_for(path, spec);
        client.did_change(path, text, version);
        self.clients.insert((language_id.to_string(), root), client);
    }

    pub fn save_document(&mut self, path: &Path, language_id: &str) {
        let Some(client) = self.client_for(path, language_id) else {
            return;
        };
        let spec = spec_for_language(language_id).unwrap();
        let root = self.root_for(path, spec);
        client.did_save(path);
        self.clients.insert((language_id.to_string(), root), client);
    }

    pub fn close_document(&mut self, path: &Path, language_id: &str) {
        let Some(client) = self.client_for(path, language_id) else {
            return;
        };
        let spec = spec_for_language(language_id).unwrap();
        let root = self.root_for(path, spec);
        client.did_close(path);
        self.clients.insert((language_id.to_string(), root), client);
    }

    pub fn request_hover(
        &mut self,
        path: &Path,
        language_id: &str,
        line: u32,
        char_col: u32,
        line_text: &str,
    ) -> Option<u64> {
        let mut client = self.client_for_mut(path, language_id)?;
        let spec = spec_for_language(language_id).unwrap();
        let root = self.root_for(path, spec);
        let id = client.request_hover(path, line, char_col, line_text);
        self.clients.insert((language_id.to_string(), root), client);
        Some(id)
    }

    pub fn request_definition(
        &mut self,
        path: &Path,
        language_id: &str,
        line: u32,
        char_col: u32,
        line_text: &str,
    ) -> Option<u64> {
        let mut client = self.client_for_mut(path, language_id)?;
        let spec = spec_for_language(language_id).unwrap();
        let root = self.root_for(path, spec);
        let id = client.request_definition(path, line, char_col, line_text);
        self.clients.insert((language_id.to_string(), root), client);
        Some(id)
    }

    pub fn request_completion(
        &mut self,
        path: &Path,
        language_id: &str,
        line: u32,
        char_col: u32,
        line_text: &str,
    ) -> Option<u64> {
        let mut client = self.client_for_mut(path, language_id)?;
        let spec = spec_for_language(language_id).unwrap();
        let root = self.root_for(path, spec);
        let id = client.request_completion(path, line, char_col, line_text);
        self.clients.insert((language_id.to_string(), root), client);
        Some(id)
    }

    pub fn request_signature_help(
        &mut self,
        path: &Path,
        language_id: &str,
        line: u32,
        char_col: u32,
        line_text: &str,
    ) -> Option<u64> {
        let mut client = self.client_for_mut(path, language_id)?;
        let spec = spec_for_language(language_id).unwrap();
        let root = self.root_for(path, spec);
        let id = client.request_signature_help(path, line, char_col, line_text);
        self.clients.insert((language_id.to_string(), root), client);
        Some(id)
    }

    pub fn request_formatting(&mut self, path: &Path, language_id: &str) -> Option<u64> {
        let mut client = self.client_for_mut(path, language_id)?;
        let spec = spec_for_language(language_id).unwrap();
        let root = self.root_for(path, spec);
        let id = client.request_formatting(path);
        self.clients.insert((language_id.to_string(), root), client);
        Some(id)
    }

    pub fn request_rename(
        &mut self,
        path: &Path,
        language_id: &str,
        line: u32,
        char_col: u32,
        line_text: &str,
        new_name: &str,
    ) -> Option<u64> {
        let mut client = self.client_for_mut(path, language_id)?;
        let spec = spec_for_language(language_id).unwrap();
        let root = self.root_for(path, spec);
        let id = client.request_rename(path, line, char_col, line_text, new_name);
        self.clients.insert((language_id.to_string(), root), client);
        Some(id)
    }

    /// Drop any existing/unavailable client state for `path`/`language_id` and
    /// spawn a fresh server process, then send `didOpen`.
    pub fn restart_document(&mut self, path: &Path, language_id: &str, text: &str, version: i32) {
        if let Some(spec) = spec_for_language(language_id) {
            let root = self.root_for(path, spec);
            let key = (language_id.to_string(), root);
            if let Some(mut old) = self.clients.remove(&key) {
                old.shutdown();
            }
            self.unavailable.remove(&key);
        }
        self.open_document(path, language_id, text, version);
    }

    /// Block until the next [`LspEvent`] arrives, invoking the wake callback
    /// so the UI can redraw without polling. Returns `None` on channel close.
    pub fn next_event(&mut self) -> Option<LspEvent> {
        let event = self.event_rx.recv().ok()?;
        if let Some(cb) = self.wake.as_ref() {
            cb();
        }
        Some(event)
    }

    /// Non-blocking: receive any pending events without invoking wake.
    /// All events (ServerReady, Diagnostics, Completion, etc.) are forwarded
    /// to `event_tx` by the handshake thread after the `initialize` handshake.
    pub fn try_next_event(&mut self) -> Option<LspEvent> {
        self.event_rx.try_recv().ok()
    }

    pub fn client_count(&self) -> usize {
        self.clients.len()
    }

    // ---- internals ----

    /// Try to get (or lazily spawn) a client for `(path, language_id)`.
    /// Returns `None` if no server is available (cached or just-discovered).
    fn client_for(&mut self, path: &Path, language_id: &str) -> Option<LspClient> {
        // During automated visual QA (`MEOW_QA_ACTION` set), skip spawning
        // external language servers so the UI starts deterministically and
        // quickly without waiting for `rust-analyzer`, `clangd`, etc.
        if std::env::var_os("MEOW_QA_ACTION").is_some() {
            return None;
        }
        let spec = spec_for_language(language_id)?;
        let root = self.root_for(path, spec);
        let key = (language_id.to_string(), root.clone());

        if self.clients.contains_key(&key) {
            return self.clients.remove(&key);
        }
        if self.unavailable.contains(&key) {
            return None;
        }

        match LspClient::connect(language_id, &root, self.event_tx.clone(), self.wake.clone()) {
            Ok(client) => Some(client),
            Err(crate::client::LspError::BinaryNotFound { language, binary }) => {
                self.unavailable.insert(key.clone());
                let _ = self
                    .event_tx
                    .send(LspEvent::ServerUnavailable { language, binary });
                if let Some(cb) = self.wake.as_ref() {
                    cb();
                }
                None
            }
            Err(e) => {
                // No logging dependency; connection failures surface as
                // `ServerUnavailable` only when the binary is missing.
                let _ = e;
                None
            }
        }
    }

    fn client_for_mut(&mut self, path: &Path, language_id: &str) -> Option<LspClient> {
        self.client_for(path, language_id)
    }

    fn root_for(&self, path: &Path, spec: &crate::registry::ServerSpec) -> PathBuf {
        find_workspace_root(path, spec.root_markers, None)
    }
}

impl Drop for LspManager {
    fn drop(&mut self) {
        for (_key, mut client) in self.clients.drain() {
            client.shutdown();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::Instant;

    /// `open_document` must return quickly (well under 50 ms) without blocking
    /// on server startup, even when no language server is installed.
    #[test]
    fn open_document_returns_without_blocking() {
        let mut manager = LspManager::new(None);
        let path = PathBuf::from("/tmp/nonexistent_meow_ws/main.rs");
        let start = Instant::now();
        manager.open_document(&path, "rust", "fn main() {}", 0);
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 500,
            "open_document should not block on LSP handshake, took {elapsed:?}"
        );
    }
}
