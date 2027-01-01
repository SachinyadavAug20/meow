//! Incoming-message dispatch: routes JSON-RPC responses, notifications, and
//! server-initiated requests into [`LspEvent`]s.

use lsp_types::notification::{Notification, PublishDiagnostics};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc;

use crate::client::PendingKind;
use crate::client_parsing::{
    parse_completion, parse_diagnostic, parse_hover, parse_inlay_hints, parse_locations,
    parse_signature_help, parse_text_edit,
};
use crate::registry::file_uri_to_path;
use crate::types::*;

/// Dispatch one incoming JSON-RPC value into an [`LspEvent`] (or `None` for
/// server-initiated requests, which are answered with `null`).
pub(crate) fn dispatch(
    client: &mut crate::client::LspClient,
    value: serde_json::Value,
) -> Option<LspEvent> {
    dispatch_raw(&client.pending, &client.transport.sender, value)
}

/// Standalone dispatch that does not require an [`LspClient`]. Used by the
/// handshake thread to forward post-handshake messages to the UI event
/// channel.
pub(crate) fn dispatch_raw(
    pending: &std::sync::Mutex<HashMap<u64, (PendingKind, PathBuf)>>,
    transport_sender: &mpsc::Sender<serde_json::Value>,
    value: serde_json::Value,
) -> Option<LspEvent> {
    // Server-initiated request: has both `id` and `method`.
    if value.get("id").is_some() && value.get("method").is_some() {
        let id = value.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        let _ = transport_sender.send(serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": null,
        }));
        return None;
    }

    // Response to a client request: has `id`, no `method`.
    if let Some(id) = value.get("id").and_then(|v| v.as_u64())
        && let Some((kind, path)) = pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&id)
    {
        return build_response_event(kind, path, &value);
    }

    // Notification: has `method`, no `id`.
    if let Some(method) = value.get("method").and_then(|v| v.as_str()) {
        return handle_notification(method, &value);
    }

    None
}

fn build_response_event(
    kind: PendingKind,
    path: PathBuf,
    value: &serde_json::Value,
) -> Option<LspEvent> {
    let result = value.get("result");
    match kind {
        PendingKind::Hover => {
            let hover = result.and_then(parse_hover);
            Some(LspEvent::Hover {
                request_id: value.get("id")?.as_u64()?,
                path,
                hover,
            })
        }
        PendingKind::Definition => {
            let locations = result.and_then(parse_locations).unwrap_or_default();
            Some(LspEvent::Definition {
                request_id: value.get("id")?.as_u64()?,
                locations,
            })
        }
        PendingKind::Completion => {
            let (items, is_incomplete) = parse_completion(result);
            Some(LspEvent::Completion {
                request_id: value.get("id")?.as_u64()?,
                path,
                items,
                is_incomplete,
            })
        }
        PendingKind::SignatureHelp => {
            let sh = result.and_then(parse_signature_help);
            match sh {
                Some((label, active_param, docs)) => Some(LspEvent::SignatureHelp {
                    request_id: value.get("id")?.as_u64()?,
                    label,
                    active_param,
                    docs,
                }),
                None => Some(LspEvent::SignatureHelp {
                    request_id: value.get("id")?.as_u64()?,
                    label: String::new(),
                    active_param: None,
                    docs: None,
                }),
            }
        }
        PendingKind::Formatting => {
            let edits = result
                .and_then(|r| r.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(parse_text_edit)
                        .collect::<Vec<LspTextEdit>>()
                })
                .unwrap_or_default();
            Some(LspEvent::Formatting {
                request_id: value.get("id")?.as_u64()?,
                path,
                edits,
            })
        }
        PendingKind::Rename => {
            let mut changes = HashMap::new();
            if let Some(changes_map) = result
                .and_then(|r| r.get("changes"))
                .and_then(|v| v.as_object())
            {
                for (uri, edits) in changes_map {
                    let path = file_uri_to_path(uri)?;
                    let edit_list: Vec<LspTextEdit> = edits
                        .as_array()?
                        .iter()
                        .filter_map(parse_text_edit)
                        .collect();
                    changes.insert(path, edit_list);
                }
            }
            Some(LspEvent::WorkspaceEdit { changes })
        }
        PendingKind::InlayHint => {
            let hints = result.and_then(parse_inlay_hints).unwrap_or_default();
            Some(LspEvent::InlayHint {
                request_id: value.get("id")?.as_u64()?,
                path,
                hints,
            })
        }
    }
}

fn handle_notification(method: &str, value: &serde_json::Value) -> Option<LspEvent> {
    match method {
        PublishDiagnostics::METHOD => {
            let params = value.get("params")?;
            // Per LSP spec, PublishDiagnosticsParams has `uri` at top level
            // of params (not nested under `textDocument`).
            let uri = params.get("uri")?.as_str()?;
            let path = file_uri_to_path(uri)?;
            let items = params
                .get("diagnostics")?
                .as_array()?
                .iter()
                .filter_map(parse_diagnostic)
                .collect();
            Some(LspEvent::Diagnostics { path, items })
        }
        _ => None,
    }
}
