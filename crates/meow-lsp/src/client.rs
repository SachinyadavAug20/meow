//! Core `LspClient` definition: handshake, notifications, requests, events.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;

pub use crate::client_error::LspError;
use crate::registry::{find_binary_in_path, path_to_file_uri, spec_for_language};
use crate::transport::{Transport, read_message};
use crate::types::*;
use lsp_types::notification::{
    DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, DidSaveTextDocument, Exit,
    Initialized, Notification,
};
use lsp_types::request::{Initialize, Request, Shutdown};

/// Kind of an outstanding request, used to route its response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingKind {
    Hover,
    Definition,
    Completion,
    SignatureHelp,
    Formatting,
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
pub struct LspClient {
    pub(crate) transport: Transport,
    /// Incoming raw JSON-RPC values from the reader thread.
    pub(crate) incoming: mpsc::Receiver<serde_json::Value>,
    pub(crate) request_id: AtomicU64,
    pub(crate) pending: std::collections::HashMap<u64, (PendingKind, PathBuf)>,
    pub(crate) capabilities: ServerCapabilities,
    pub(crate) event_tx: mpsc::Sender<LspEvent>,
    pub(crate) language: String,
    pub(crate) root: PathBuf,
    pub(crate) binary_name: String,
}

impl LspClient {
    /// Spawn the server (via `registry`), run the `initialize` handshake, and
    /// send the `initialized` notification. Returns the client ready to serve
    /// notifications and requests.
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

        let (incoming_tx, incoming) = mpsc::channel();
        let reader_tx = incoming_tx.clone();
        thread::spawn(move || {
            let mut reader = std::io::BufReader::new(stdout);
            while let Ok(Some(value)) = read_message(&mut reader) {
                if reader_tx.send(value).is_err() {
                    break;
                }
            }
        });

        let mut client = Self {
            transport,
            incoming,
            request_id: AtomicU64::new(0),
            pending: std::collections::HashMap::new(),
            capabilities: ServerCapabilities::default(),
            event_tx: event_tx.clone(),
            language: language.to_string(),
            root: root.to_path_buf(),
            binary_name,
        };

        client.perform_handshake()?;
        Ok(client)
    }

    pub(crate) fn next_id(&self) -> u64 {
        self.request_id.fetch_add(1, Ordering::Relaxed) + 1
    }

    fn perform_handshake(&mut self) -> Result<(), LspError> {
        let id = self.next_id();
        let params = serde_json::json!({
            "processId": null,
            "rootUri": path_to_file_uri(&self.root),
            "capabilities": {
                "workspace": {
                    "applyEdit": true,
                    "configuration": true,
                    "workspaceEdit": { "documentChanges": true },
                    "didChangeConfiguration": { "dynamicRegistration": true },
                    "executeCommand": { "dynamicRegistration": true },
                },
                "textDocument": {
                    "synchronization": { "dynamicRegistration": true, "willSave": true, "willSaveWaitUntil": true },
                    "completion": { "dynamicRegistration": true, "completionItem": { "snippetSupport": true } },
                    "hover": { "dynamicRegistration": true },
                    "signatureHelp": { "dynamicRegistration": true },
                    "definition": { "dynamicRegistration": true },
                    "documentFormatting": { "dynamicRegistration": true },
                },
            },
            "clientInfo": { "name": "meow", "version": "0.1.0" },
        });
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": Initialize::METHOD,
            "params": params,
        });
        self.transport
            .sender
            .send(msg)
            .map_err(|_| LspError::TransportClosed)?;

        // Read incoming messages until we get the initialize response.
        // Respond to any server-initiated requests (e.g. workspace/configuration)
        // with `null` so servers never stall waiting for a reply.
        let mut resp: Option<serde_json::Value> = None;
        while resp.is_none() {
            let value = self.next_raw().ok_or(LspError::NoResponse)?;
            if value.get("id").and_then(|v| v.as_u64()) == Some(id) && value.get("method").is_none()
            {
                resp = Some(value);
            } else if value.get("id").is_some() && value.get("method").is_some() {
                // Server-initiated request: answer `null`.
                let rid = value.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                let _ = self.transport.sender.send(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": rid,
                    "result": null,
                }));
            }
            // Notifications during handshake are ignored.
        }
        let resp = resp.unwrap();
        self.parse_capabilities(&resp);

        // `initialized` is a notification (no response expected).
        self.notify(Initialized::METHOD, serde_json::json!({}));
        let _ = self.event_tx.send(LspEvent::ServerReady {
            language: self.language.clone(),
            server_name: self.binary_name.clone(),
        });
        Ok(())
    }

    /// Read one raw incoming JSON-RPC value from the reader thread.
    fn next_raw(&mut self) -> Option<serde_json::Value> {
        self.incoming.recv().ok()
    }

    /// Block until the next incoming message is available and dispatch it into
    /// an [`LspEvent`]. Responses to pending requests are converted into the
    /// matching event; server-initiated requests are answered with `null`;
    /// notifications are forwarded. Returns `None` when the channel closes.
    pub fn next_event(&mut self) -> Option<LspEvent> {
        let value = self.next_raw()?;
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
        self.notify(
            DidOpenTextDocument::METHOD,
            serde_json::json!({
                "textDocument": {
                    "uri": path_to_file_uri(path),
                    "languageId": language_id,
                    "version": version,
                    "text": text,
                },
            }),
        );
    }

    pub fn did_change(&self, path: &Path, text: &str, version: i32) {
        self.notify(
            DidChangeTextDocument::METHOD,
            serde_json::json!({
                "textDocument": { "uri": path_to_file_uri(path), "version": version },
                "contentChanges": [{ "text": text }],
            }),
        );
    }

    pub fn did_save(&self, path: &Path) {
        self.notify(
            DidSaveTextDocument::METHOD,
            serde_json::json!({ "textDocument": { "uri": path_to_file_uri(path) } }),
        );
    }

    pub fn did_close(&self, path: &Path) {
        self.notify(
            DidCloseTextDocument::METHOD,
            serde_json::json!({ "textDocument": { "uri": path_to_file_uri(path) } }),
        );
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
        let _ = self
            .incoming
            .recv_timeout(std::time::Duration::from_secs(2));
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
    pub fn capabilities(&self) -> &ServerCapabilities {
        &self.capabilities
    }

    fn parse_capabilities(&mut self, resp: &serde_json::Value) {
        let caps = resp.get("result").and_then(|r| r.get("capabilities"));
        let mut c = ServerCapabilities::default();
        if let Some(td) = caps.and_then(|c| c.get("textDocument")) {
            if let Some(hover) = td.get("hover") {
                c.hover_provider = hover.is_object() || hover.as_bool().unwrap_or(false);
            }
            if let Some(def) = td.get("definition") {
                c.definition_provider = def.is_object() || def.as_bool().unwrap_or(false);
            }
            if let Some(comp) = td.get("completion") {
                c.completion_provider = comp.is_object() || comp.as_bool().unwrap_or(false);
                if let Some(items) = comp.get("triggerCharacters").and_then(|v| v.as_array()) {
                    c.trigger_characters = items
                        .iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect();
                }
            }
            if let Some(fmt) = td.get("documentFormatting") {
                c.formatting_provider = fmt.is_object() || fmt.as_bool().unwrap_or(false);
            }
        }
        self.capabilities = c;
    }
}

pub use crate::client_parsing::{char_col_to_utf16_col, utf16_col_to_char_col};
