//! `meow-lsp` integration for `EditorView` — lifecycle and wake bridge.
//!
//! Owns the `LspManager`, runs a zero-polling wake bridge (a single
//! `cx.spawn` task that blocks on the manager's wake signal via the
//! background executor, then drains `LspEvent`s on the UI thread), and syncs
//! document open/change/save/close to the language server.
//!
//! Event handling and pending-action dispatch live in `view_lsp_events.rs`.
//! `meow-core`/`meow-engine` stay pure: this is the only file that touches
//! `meow_lsp::LspManager`.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;

use gpui::Context;
use meow_core::Language;
use meow_lsp::manager::{LspManager, WakeCallback};
use meow_lsp::types::*;

use crate::view::EditorView;

impl EditorView {
    /// Initialize the `LspManager` and spawn the zero-polling wake task.
    ///
    /// The wake callback sends `()` on a `std::sync::mpsc` channel; the spawn
    /// task blocks on the receiver in the background executor (so the UI thread
    /// is never blocked), then drains `LspEvent`s and calls `cx.notify()`.
    pub(crate) fn lsp_init(&mut self, cx: &mut Context<Self>) {
        let (wake_tx, wake_rx) = mpsc::channel::<()>();
        let wake_rx_arc = Arc::new(std::sync::Mutex::new(wake_rx));
        let wake: WakeCallback = Arc::new(move || {
            let _ = wake_tx.send(());
        });
        let lsp = LspManager::new(Some(wake));

        // Zero-polling wake task: blocks on the wake signal in the background
        // executor, then drains LSP events on the UI thread and notifies.
        cx.spawn(async move |this, cx| {
            loop {
                let wake_rx_for_task = wake_rx_arc.clone();
                let _ = cx
                    .background_executor()
                    .spawn(async move {
                        let guard = wake_rx_for_task.lock().unwrap_or_else(|e| e.into_inner());
                        let _ = guard.recv();
                    })
                    .await;
                let Some(view) = this.upgrade() else {
                    continue;
                };
                view.update(cx, |view, cx| {
                    while let Some(event) = view.lsp.try_next_event() {
                        view.handle_lsp_event(event, cx);
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();

        self.lsp = lsp;
    }

    /// Open (lazily spawn the server for) the active buffer's document.
    /// Called on startup and whenever the active tab changes.
    pub(crate) fn lsp_open_active_document(&mut self) {
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let Some(path) = buf.path.clone() else {
            return;
        };
        let language_id = language_id_string(buf.language);
        if language_id.is_empty() {
            return;
        }
        let text = buffer_full_text(buf);
        let version = self.doc_version(&path);
        // `buf` borrow ends here; `self.lsp` is mutably borrowed below.
        self.lsp.open_document(&path, &language_id, &text, version);
    }

    /// Notify the server that the active buffer's text changed.
    /// Call after each edit; versions are tracked per path so we only send
    /// when the revision actually advanced. Version is strictly monotonic
    /// (never decreases on undo) so the LSP server never sees a stale version.
    pub(crate) fn lsp_sync_active_document(&mut self) {
        // Extract everything under one immutable borrow, then release it.
        let Some((path, language_id, buf_revision)) = self.get_buffer().and_then(|buf| {
            let path = buf.path.clone()?;
            let language_id = language_id_string(buf.language);
            (!language_id.is_empty()).then_some((path, language_id, buf.revision as i32))
        }) else {
            return;
        };
        // Strictly monotonic: never send a version lower than the last one sent,
        // even if Buffer::undo() decreased `buf.revision`.
        let prev = self.doc_versions.get(&path).copied().unwrap_or(0);
        let version = prev.max(buf_revision);
        if version == prev {
            return; // no change since last sync
        }
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let text = buffer_full_text(buf);
        self.lsp
            .change_document(&path, &language_id, &text, version);
        self.doc_versions.insert(path, version);
        // Edits dismiss any open hover popup.
        self.session.lsp_state.dismiss_hover();
    }

    /// Notify the server the active buffer was saved.
    pub(crate) fn lsp_save_active_document(&mut self) {
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let Some(path) = buf.path.clone() else {
            return;
        };
        let language_id = language_id_string(buf.language);
        if language_id.is_empty() {
            return;
        }
        self.lsp.save_document(&path, &language_id);
    }

    /// Close the LSP document for `path` (used when a tab is closed before the
    /// buffer is removed from the workspace).
    pub(crate) fn lsp_close_document_for_path(&mut self, path: &PathBuf, language: Language) {
        let language_id = language_id_string(language);
        if language_id.is_empty() {
            return;
        }
        self.lsp.close_document(path, &language_id);
        self.session.lsp_state.clear_diagnostics(path);
        self.doc_versions.remove(path);
    }

    /// Current document version for `path`, defaulting to 0.
    fn doc_version(&self, path: &PathBuf) -> i32 {
        self.doc_versions.get(path).copied().unwrap_or(0)
    }
}

/// Convert a `meow_core::Language` to an LSP `languageId` string.
pub(crate) fn language_id_string(lang: Language) -> String {
    match lang {
        Language::PlainText => String::new(),
        Language::Rust => "rust".to_string(),
        Language::Toml => "toml".to_string(),
        Language::TypeScript => "typescript".to_string(),
        Language::JavaScript => "javascript".to_string(),
        Language::Python => "python".to_string(),
        Language::Go => "go".to_string(),
        Language::Json => "json".to_string(),
        Language::Markdown => "markdown".to_string(),
        Language::Html => "html".to_string(),
        Language::Css => "css".to_string(),
        Language::Scss => "scss".to_string(),
        Language::Xml => "xml".to_string(),
        Language::Vue => "vue".to_string(),
        Language::Svelte => "svelte".to_string(),
        Language::C => "c".to_string(),
        Language::Cpp => "cpp".to_string(),
        Language::CSharp => "csharp".to_string(),
        Language::Java => "java".to_string(),
        Language::Kotlin => "kotlin".to_string(),
        Language::Swift => "swift".to_string(),
        Language::Zig => "zig".to_string(),
        Language::Dart => "dart".to_string(),
        Language::Scala => "scala".to_string(),
        Language::Ruby => "ruby".to_string(),
        Language::Php => "php".to_string(),
        Language::Lua => "lua".to_string(),
        Language::Elixir => "elixir".to_string(),
        Language::Haskell => "haskell".to_string(),
        Language::R => "r".to_string(),
        Language::Julia => "julia".to_string(),
        Language::Sql => "sql".to_string(),
        Language::Yaml => "yaml".to_string(),
        Language::Shell => "shell".to_string(),
        Language::Dockerfile => "dockerfile".to_string(),
        Language::Makefile => "makefile".to_string(),
        Language::Nix => "nix".to_string(),
        Language::Terraform => "terraform".to_string(),
        Language::Graphql => "graphql".to_string(),
        Language::Env => "env".to_string(),
        Language::Wasm => "wasm".to_string(),
        Language::Diff => "diff".to_string(),
    }
}

/// Convert an `meow_lsp::types::DiagnosticSeverity` to the engine's severity.
pub(crate) fn to_severity(sev: DiagnosticSeverity) -> meow_engine::lsp_state::DiagnosticSeverity {
    match sev {
        DiagnosticSeverity::Error => meow_engine::lsp_state::DiagnosticSeverity::Error,
        DiagnosticSeverity::Warning => meow_engine::lsp_state::DiagnosticSeverity::Warning,
        DiagnosticSeverity::Info => meow_engine::lsp_state::DiagnosticSeverity::Info,
        DiagnosticSeverity::Hint => meow_engine::lsp_state::DiagnosticSeverity::Hint,
    }
}

/// Full text of a `Buffer`, joined across lines with newlines.
pub(crate) fn buffer_full_text(buf: &meow_core::Buffer) -> String {
    (0..buf.line_count())
        .filter_map(|i| buf.line_str(i))
        .collect::<Vec<_>>()
        .join("\n")
}
