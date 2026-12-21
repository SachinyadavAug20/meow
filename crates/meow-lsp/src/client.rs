//! Core `LspClient` definition: handshake, notifications, requests, events.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

use crate::broadcast::Broadcaster;
pub use crate::client_error::LspError;
use crate::client_handshake;
use crate::registry::{find_binary_in_path, path_to_file_uri, spec_for_language};
use crate::transport::{Transport, read_message};
use crate::types::*;
use lsp_types::notification::{
    DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, DidSaveTextDocument, Exit,
    Notification,
};
use lsp_types::request::{Request, Shutdown};

/// Debug tracing gated behind `MEOW_LSP_DEBUG=1`. Prints to stderr so users
/// can diagnose server issues without modifying code.
#[allow(unused_macros)]
macro_rules! lsp_debug {
    ($($arg:tt)*) => {
        if std::env::var_os("MEOW_LSP_DEBUG").is_some() {
            eprintln!("[meow-lsp] {}", format!($($arg)*));
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingKind {
    Hover,
    Definition,
    Completion,
    SignatureHelp,
    Formatting,
    Rename,
}

#[derive(Debug, Clone, Default)]
pub struct ServerCapabilities {
    pub trigger_characters: Vec<String>,
    pub hover_provider: bool,
    pub definition_provider: bool,
    pub completion_provider: bool,
    pub formatting_provider: bool,
}

/// A single language-server session.
///
/// The `initialize` handshake runs on a background thread so `connect()` never
/// blocks the UI thread waiting for server startup. Notifications
/// (`didOpen`, `didChange`, …) that arrive before `initialized` has been sent
/// are queued in `pending_notifications` and flushed in order immediately
/// after `initialized`, so the server never receives `didOpen` before
/// `initialized` (an LSP protocol violation).
pub struct LspClient {
    pub(crate) transport: Transport,
    /// Broadcasts incoming server messages to both the handshake thread and the
    /// main event loop. Must be kept alive for the duration of the client.
    #[allow(dead_code)]
    pub(crate) broadcaster: Broadcaster,
    /// Receiver for the main event loop (reads diagnostics, responses, etc.).
    pub(crate) main_rx: mpsc::Receiver<serde_json::Value>,
    pub(crate) request_id: AtomicU64,
    /// Pending request IDs, shared with the handshake thread so it can route
    /// responses after `initialized`.
    pub(crate) pending: Arc<Mutex<HashMap<u64, (PendingKind, PathBuf)>>>,
    /// Queued notifications sent before `initialized`; flushed after the
    /// handshake completes.
    pub(crate) pending_notifications: Arc<Mutex<Vec<serde_json::Value>>>,
    /// Set to `true` once the handshake has sent `initialized`.
    pub(crate) initialized: Arc<AtomicBool>,
    /// Server capabilities, populated by the background handshake thread.
    pub(crate) capabilities: Arc<Mutex<ServerCapabilities>>,
    pub(crate) event_tx: mpsc::Sender<LspEvent>,
    pub(crate) language: String,
    pub(crate) root: PathBuf,
    pub(crate) binary_name: String,
}

impl LspClient {
    /// Spawn the server (via `registry`) and kick off the `initialize`
    /// handshake on a background thread. Returns immediately without blocking
    /// the caller — the UI thread is never stalled waiting for server startup.
    pub fn connect(
        language: &str,
        root: &Path,
        event_tx: mpsc::Sender<LspEvent>,
    ) -> Result<Self, LspError> {
        let spec = spec_for_language(language).ok_or(LspError::UnknownLanguage)?;
        let binary = find_binary_in_path(spec.binary)
            .or_else(|| {
                spec.fallback_binaries
                    .iter()
                    .find_map(|b| find_binary_in_path(b))
            })
            .ok_or_else(|| LspError::BinaryNotFound {
                language: language.to_string(),
                binary: spec.binary.to_string(),
            })?;
        let binary_name = std::path::Path::new(&binary)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(binary.as_str())
            .to_string();

        let mut command = Command::new(&binary);
        for arg in spec.args_for(&binary) {
            command.arg(arg);
        }
        let (transport, stdout) = Transport::spawn(command)?;

        let broadcaster = Broadcaster::default();
        let reader_broadcaster = broadcaster.clone();
        thread::spawn(move || {
            let mut reader = std::io::BufReader::new(stdout);
            while let Ok(Some(value)) = read_message(&mut reader) {
                reader_broadcaster.send(value);
            }
        });

        let main_rx = broadcaster.add_receiver();
        let hs_rx = broadcaster.add_receiver();

        let client = Self {
            transport,
            broadcaster,
            main_rx,
            request_id: AtomicU64::new(0),
            pending: Arc::new(Mutex::new(HashMap::new())),
            pending_notifications: Arc::new(Mutex::new(Vec::new())),
            initialized: Arc::new(AtomicBool::new(false)),
            capabilities: Arc::new(Mutex::new(ServerCapabilities::default())),
            event_tx: event_tx.clone(),
            language: language.to_string(),
            root: root.to_path_buf(),
            binary_name,
        };

        // Handshake runs on a background thread so connect() never blocks
        // the UI thread waiting for the server's `initialize` response.
        let hs_sender = client.transport.sender.clone();
        let hs_incoming = hs_rx;
        let hs_event_tx = client.event_tx.clone();
        let hs_caps = Arc::clone(&client.capabilities);
        let hs_language = client.language.clone();
        let hs_binary_name = client.binary_name.clone();
        let hs_root = client.root.clone();
        let hs_pending = Arc::clone(&client.pending_notifications);
        let hs_initialized = Arc::clone(&client.initialized);
        let hs_pending_map = Arc::clone(&client.pending);
        let hs_transport_sender = client.transport.sender.clone();
        thread::spawn(move || {
            let _ = client_handshake::perform_handshake(
                hs_sender,
                hs_incoming,
                hs_event_tx,
                hs_caps,
                hs_language,
                hs_binary_name,
                hs_root,
                hs_pending,
                hs_initialized,
                hs_pending_map,
                hs_transport_sender,
            );
        });

        Ok(client)
    }

    pub(crate) fn next_id(&self) -> u64 {
        self.request_id.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Block until the next incoming message is available and dispatch it into
    /// an [`LspEvent`]. Responses to pending requests are converted into the
    /// matching event; server-initiated requests are answered with `null`;
    /// notifications are forwarded. Returns `None` when the channel closes.
    pub fn next_event(&mut self) -> Option<LspEvent> {
        let value = self.main_rx.recv().ok()?;
        crate::client_dispatch::dispatch(self, value)
    }

    /// Non-blocking: dispatch the next incoming message if one is already
    /// available, otherwise return `None`.
    pub fn try_next_event(&mut self) -> Option<LspEvent> {
        let value = self
            .main_rx
            .recv_timeout(std::time::Duration::from_millis(100))
            .ok()?;
        crate::client_dispatch::dispatch(self, value)
    }

    /// Send a notification (no response expected).
    pub fn notify(&self, method: &str, params: serde_json::Value) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
        });
        let _ = self.transport.sender.send(msg);
    }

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
            self.pending_notifications.lock().unwrap().push(msg);
        }
    }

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
            self.pending_notifications.lock().unwrap().push(msg);
        }
    }

    pub fn did_save(&self, path: &Path) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": DidSaveTextDocument::METHOD,
            "params": { "textDocument": { "uri": path_to_file_uri(path) } },
        });
        if self.initialized.load(Ordering::Relaxed) {
            let _ = self.transport.sender.send(msg);
        } else {
            self.pending_notifications.lock().unwrap().push(msg);
        }
    }

    pub fn did_close(&self, path: &Path) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": DidCloseTextDocument::METHOD,
            "params": { "textDocument": { "uri": path_to_file_uri(path) } },
        });
        if self.initialized.load(Ordering::Relaxed) {
            let _ = self.transport.sender.send(msg);
        } else {
            self.pending_notifications.lock().unwrap().push(msg);
        }
    }

    pub fn shutdown(&mut self) {
        let id = self.next_id();
        let _ = self.transport.sender.send(serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": Shutdown::METHOD,
            "params": null,
        }));
        // Best-effort wait for the shutdown response.
        let _ = self.main_rx.recv_timeout(std::time::Duration::from_secs(2));
        let _ = self.transport.sender.send(serde_json::json!({
            "jsonrpc": "2.0",
            "method": Exit::METHOD,
            "params": null,
        }));
    }

    pub fn language(&self) -> &str {
        &self.language
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn capabilities(&self) -> Arc<Mutex<ServerCapabilities>> {
        Arc::clone(&self.capabilities)
    }
}

pub use crate::client_parsing::{char_col_to_utf16_col, utf16_col_to_char_col};
