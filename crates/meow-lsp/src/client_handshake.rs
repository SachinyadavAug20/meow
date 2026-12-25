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
    wake: Option<crate::manager::WakeCallback>,
) -> Result<(), LspError> {
    // Send an `LspEvent` and invoke the wake callback so the UI redraws.
    let send_event = |event_tx: &mpsc::Sender<LspEvent>,
                      event: LspEvent,
                      wake: &Option<crate::manager::WakeCallback>| {
        let _ = event_tx.send(event);
        if let Some(cb) = wake {
            cb();
        }
    };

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

    // Parse capabilities. Look both at top-level caps (LSP 3.x style) and
    // under `capabilities.textDocument` (older style). Top-level wins.
    let caps = resp.get("result").and_then(|r| r.get("capabilities"));
    let mut c = ServerCapabilities::default();

    // Top-level (LSP 3.x style): hoverProvider, definitionProvider, etc.
    if let Some(hover) = caps.and_then(|c| c.get("hoverProvider")) {
        c.hover_provider = hover.is_object() || hover.as_bool().unwrap_or(false);
    }
    if let Some(def) = caps.and_then(|c| c.get("definitionProvider")) {
        c.definition_provider = def.is_object() || def.as_bool().unwrap_or(false);
    }
    if let Some(comp) = caps.and_then(|c| c.get("completionProvider")) {
        c.completion_provider = comp.is_object() || comp.as_bool().unwrap_or(false);
        if let Some(items) = comp.get("triggerCharacters").and_then(|v| v.as_array()) {
            c.trigger_characters = items
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
        }
    }
    if let Some(fmt) = caps.and_then(|c| c.get("documentFormattingProvider")) {
        c.formatting_provider = fmt.is_object() || fmt.as_bool().unwrap_or(false);
    }
    if let Some(sig) = caps.and_then(|c| c.get("signatureHelpProvider")) {
        c.signature_help_provider = sig.is_object() || sig.as_bool().unwrap_or(false);
    }
    if let Some(ren) = caps.and_then(|c| c.get("renameProvider")) {
        c.rename_provider = ren.is_object() || ren.as_bool().unwrap_or(false);
    }
    if let Some(tds) = caps.and_then(|c| c.get("textDocumentSync")) {
        c.text_document_sync = tds.as_u64().unwrap_or(0) as u8;
    }

    // Older style: under capabilities.textDocument (overridden by top-level).
    if let Some(td) = caps.and_then(|c| c.get("textDocument")) {
        if !c.hover_provider
            && let Some(hover) = td.get("hover")
        {
            c.hover_provider = hover.is_object() || hover.as_bool().unwrap_or(false);
        }
        if !c.definition_provider
            && let Some(def) = td.get("definition")
        {
            c.definition_provider = def.is_object() || def.as_bool().unwrap_or(false);
        }
        if !c.completion_provider
            && let Some(comp) = td.get("completion")
        {
            c.completion_provider = comp.is_object() || comp.as_bool().unwrap_or(false);
        }
        if !c.formatting_provider
            && let Some(fmt) = td.get("documentFormatting")
        {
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

    // Flush any notifications queued before `initialized`, in order, BEFORE
    // marking initialized = true. This ensures the server never receives
    // didOpen/didChange before initialized (an LSP protocol violation).
    let queued = std::mem::take(
        &mut *pending_notifications
            .lock()
            .unwrap_or_else(|e| e.into_inner()),
    );
    for msg in queued {
        let _ = sender.send(msg);
    }

    // Publish initialized with Release ordering so the flush above is visible
    // to any reader that acquires with Acquire.
    initialized.store(true, Ordering::Release);

    send_event(
        &event_tx,
        LspEvent::ServerReady {
            language,
            server_name: binary_name,
        },
        &wake,
    );

    // After the handshake, forward all remaining incoming messages as
    // [`LspEvent`]s on `event_tx`. This runs until the server closes the
    // transport, ensuring no message is ever lost.
    while let Ok(value) = incoming.recv() {
        if let Some(event) = dispatch_raw(&pending_map, &transport_sender, value) {
            send_event(&event_tx, event, &wake);
        }
    }
    Ok(())
}
