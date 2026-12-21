//! `initialize` handshake performed on a background thread.
//!
//! Kept in its own module so `client.rs` stays under the file-size cap.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use lsp_types::notification::{Initialized, Notification};
use lsp_types::request::Request;

use crate::{
    client::PendingKind, client::ServerCapabilities, client_dispatch::dispatch_raw,
    client_error::LspError, registry::path_to_file_uri, types::LspEvent,
};

/// Perform the `initialize` handshake on a background thread.
///
/// Sends `initialize`, waits for the response, parses server
/// capabilities, sends the `initialized` notification, then flushes any
/// notifications queued before `initialized` (didOpen, didChange, …) so the
/// server never receives them out of order. Pushes `LspEvent::ServerReady`.
///
/// After the handshake, this thread becomes the message dispatcher: it reads
/// every remaining incoming server message and forwards it as an [`LspEvent`]
/// on `event_tx`. This guarantees no message is lost between the handshake
/// thread and the main event loop.
#[allow(clippy::too_many_arguments)]
pub(crate) fn perform_handshake(
    sender: mpsc::Sender<serde_json::Value>,
    incoming: mpsc::Receiver<serde_json::Value>,
    event_tx: mpsc::Sender<LspEvent>,
    capabilities: Arc<Mutex<ServerCapabilities>>,
    language: String,
    binary_name: String,
    root: PathBuf,
    pending_notifications: Arc<Mutex<Vec<serde_json::Value>>>,
    initialized: Arc<std::sync::atomic::AtomicBool>,
    pending_map: Arc<Mutex<HashMap<u64, (PendingKind, PathBuf)>>>,
    transport_sender: mpsc::Sender<serde_json::Value>,
) -> Result<(), LspError> {
    let id: u64 = 1;
    let params = serde_json::json!({
        "processId": null,
        "rootUri": path_to_file_uri(&root),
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
        "method": lsp_types::request::Initialize::METHOD,
        "params": params,
    });
    sender.send(msg).map_err(|_| LspError::TransportClosed)?;

    // Read incoming messages until we get the initialize response.
    let mut resp: Option<serde_json::Value> = None;
    while resp.is_none() {
        let value = incoming.recv().map_err(|_| LspError::NoResponse)?;
        if value.get("id").and_then(|v| v.as_u64()) == Some(id) && value.get("method").is_none() {
            resp = Some(value);
        } else if value.get("id").is_some() && value.get("method").is_some() {
            // Server-initiated request: answer `null`.
            let rid = value.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
            let _ = sender.send(serde_json::json!({
                "jsonrpc": "2.0",
                "id": rid,
                "result": null,
            }));
        }
        // Notifications during handshake are ignored.
    }
    let resp = resp.unwrap();

    // Parse capabilities.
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
    *capabilities.lock().unwrap_or_else(|e| e.into_inner()) = c;

    // `initialized` is a notification (no response expected).
    let initialized_msg = serde_json::json!({
        "jsonrpc": "2.0",
        "method": Initialized::METHOD,
        "params": {},
    });
    sender
        .send(initialized_msg)
        .map_err(|_| LspError::TransportClosed)?;
    initialized.store(true, Ordering::Relaxed);

    // Flush any notifications queued before `initialized`, in order.
    let queued = std::mem::take(
        &mut *pending_notifications
            .lock()
            .unwrap_or_else(|e| e.into_inner()),
    );
    for msg in queued {
        let _ = sender.send(msg);
    }

    let _ = event_tx.send(LspEvent::ServerReady {
        language,
        server_name: binary_name,
    });

    // After the handshake, forward all remaining incoming messages as
    // [`LspEvent`]s on `event_tx`. This runs until the server closes the
    // transport, ensuring no message is ever lost.
    loop {
        let value = match incoming.recv() {
            Ok(v) => v,
            Err(_) => break, // channel closed
        };
        if let Some(event) = dispatch_raw(&pending_map, &transport_sender, value) {
            let _ = event_tx.send(event);
        }
    }
    Ok(())
}
