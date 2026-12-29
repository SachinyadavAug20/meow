//! # meow-lsp
//!
//! A lightweight, pure-Rust LSP client powered by [`lsp-types`] + [`serde_json`] +
//! `std::process::Command` + OS threads.
//!
//! Zero heavy runtimes: **no tokio, no gpui, no rmpv, no nvim**.
//!
//! The crate spawns one language-server process per `(language_id,
//! workspace_root)` pair, speaks JSON-RPC 2.0 over stdio, and forwards
//! [`LspEvent`]s to an `mpsc` channel for the UI layer to consume. When no
//! language server is installed for a language, a built-in zero-LSP local
//! completion & symbol engine (`local_complete`) provides instant autocomplete
//! as an automatic fallback.
//!
//! ## Architecture
//!
//! - [`types`] — meow-native LSP domain types decoupled from raw `lsp_types`.
//! - [`transport`] — JSON-RPC 2.0 stdio framing + writer/reader OS threads.
//! - [`registry`] — language-server specs, binary discovery, workspace-root
//!   detection, `file://` URI helpers.
//! - [`client`] — per-server LSP client: initialize handshake, notification &
//!   request methods, UTF-16 ↔ char-column conversion.
//! - [`manager`] — `LspManager` holding all clients, lazy spawning, cached
//!   unavailability, clean `Drop` shutdown, wake callback.
//! - [`local_complete`] — zero-LSP local buffer-word & symbol completion
//!   fallback.

pub mod binary_discovery;
pub mod broadcast;
pub mod client;
pub mod client_dispatch;
pub mod client_error;
pub mod client_handshake;
pub mod client_notifications;
pub mod client_parsing;
pub mod client_requests;
pub mod current_token;
pub mod local_complete;
pub mod manager;
pub mod registry;
pub mod transport;
pub mod types;
pub mod workspace_root;

pub use binary_discovery::find_binary_in_path;
pub use client::LspClient;
pub use client::{PendingKind, ServerCapabilities};
pub use types::*;
