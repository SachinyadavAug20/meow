//! Pure `LspState` owned by `EditorSession`.
//!
//! Zero IO, zero threads, zero `gpui`/`meow-lsp`/`tokio` dependencies. Holds
//! the diagnostics store, hover card state, the path-aware jumplist, active
//! server status, and the pending-LSP-action mailbox. The UI layer owns the
//! `LspManager` and drives it from here.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::lsp_diagnostics::HoverPopupState;
pub use crate::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic, LspServerStatus};
use crate::lsp_jumplist::LspJumplist;
pub use crate::lsp_jumplist::LspPendingAction;

/// Kind of a completion item (engine-native, decoupled from `lsp_types`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompletionKind {
    #[default]
    Text,
    Function,
    Method,
    Struct,
    Enum,
    Variable,
    Field,
    Keyword,
    Module,
    Snippet,
    Other,
}

impl CompletionKind {
    pub fn badge_label(&self) -> &'static str {
        match self {
            CompletionKind::Function => "fn",
            CompletionKind::Method => "m",
            CompletionKind::Struct => "st",
            CompletionKind::Enum => "en",
            CompletionKind::Variable => "vr",
            CompletionKind::Field => "fd",
            CompletionKind::Keyword => "kw",
            CompletionKind::Module => "md",
            CompletionKind::Snippet => "sp",
            CompletionKind::Text => "tx",
            CompletionKind::Other => "?",
        }
    }
}

/// Pure LSP state owned by `EditorSession`.
#[derive(Debug, Clone, Default)]
pub struct LspState {
    /// Diagnostics per file path.
    pub diagnostics: HashMap<PathBuf, Vec<EngineDiagnostic>>,
    /// Open hover card state.
    pub hover: Option<HoverPopupState>,
    /// Path-aware jumplist for `gd` / `Ctrl+o` / `Ctrl+i`.
    pub jumplist: LspJumplist,
    /// `language_id` -> server name (e.g. `"rust"` -> `"rust-analyzer"`).
    pub active_servers: HashMap<String, String>,
    /// Per-language lifecycle status (Starting / Ready / Unavailable / Crashed).
    pub server_statuses: HashMap<String, LspServerStatus>,
    /// Action set by the engine awaiting UI dispatch.
    pub pending_lsp_action: Option<LspPendingAction>,
}

impl LspState {
    /// Replace the diagnostics for `path`.
    pub fn set_diagnostics(&mut self, path: PathBuf, items: Vec<EngineDiagnostic>) {
        self.diagnostics.insert(path, items);
    }

    /// Clear diagnostics for `path` (e.g. on tab close).
    pub fn clear_diagnostics(&mut self, path: &PathBuf) {
        self.diagnostics.remove(path);
    }

    /// Diagnostics for `path`, or empty.
    pub fn diagnostics_for(&self, path: &PathBuf) -> &[EngineDiagnostic] {
        self.diagnostics
            .get(path)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// `(error_count, warning_count)` for `path`.
    pub fn counts_for(&self, path: &PathBuf) -> (usize, usize) {
        let mut errors = 0usize;
        let mut warnings = 0usize;
        for d in self.diagnostics_for(path) {
            match d.severity {
                DiagnosticSeverity::Error => errors += 1,
                DiagnosticSeverity::Warning => warnings += 1,
                DiagnosticSeverity::Info | DiagnosticSeverity::Hint => {}
            }
        }
        (errors, warnings)
    }

    /// Diagnostics on `line` of `path`.
    pub fn diagnostics_at_line(&self, path: &PathBuf, line: usize) -> Vec<&EngineDiagnostic> {
        self.diagnostics_for(path)
            .iter()
            .filter(|d| d.line == line)
            .collect()
    }

    /// Next diagnostic after `(cur_line, cur_col)`, wrapping around.
    pub fn next_diagnostic(
        &self,
        path: &PathBuf,
        cur_line: usize,
        cur_col: usize,
    ) -> Option<(usize, usize)> {
        let items: Vec<(usize, usize)> = self
            .diagnostics_for(path)
            .iter()
            .map(|d| (d.line, d.start_col))
            .collect();
        if items.is_empty() {
            return None;
        }
        let after = items
            .iter()
            .find(|&&(l, c)| l > cur_line || (l == cur_line && c > cur_col));
        match after {
            Some(pos) => Some(*pos),
            None => Some(items[0]),
        }
    }

    /// Previous diagnostic before `(cur_line, cur_col)`, wrapping around.
    pub fn prev_diagnostic(
        &self,
        path: &PathBuf,
        cur_line: usize,
        cur_col: usize,
    ) -> Option<(usize, usize)> {
        let items: Vec<(usize, usize)> = self
            .diagnostics_for(path)
            .iter()
            .map(|d| (d.line, d.start_col))
            .collect();
        if items.is_empty() {
            return None;
        }
        let before = items
            .iter()
            .rev()
            .find(|&&(l, c)| l < cur_line || (l == cur_line && c < cur_col));
        match before {
            Some(pos) => Some(*pos),
            None => Some(items[items.len() - 1]),
        }
    }

    /// Show the hover card.
    pub fn show_hover(
        &mut self,
        markdown: String,
        diagnostics: Vec<String>,
        anchor_line: usize,
        anchor_col: usize,
    ) {
        self.hover = Some(HoverPopupState {
            markdown,
            diagnostics,
            anchor_line,
            anchor_col,
        });
    }

    /// Dismiss the hover card.
    pub fn dismiss_hover(&mut self) {
        self.hover = None;
    }

    /// Record that a server is starting up for `language_id`.
    pub fn set_server_starting(&mut self, language_id: String) {
        self.server_statuses
            .insert(language_id, LspServerStatus::Starting);
    }

    /// Record that a server is ready for `language_id`.
    pub fn set_active_server(&mut self, language_id: String, server_name: String) {
        self.active_servers.insert(language_id.clone(), server_name);
        self.server_statuses
            .insert(language_id, LspServerStatus::Ready);
    }

    /// Clear the active server for `language_id` (e.g. on unavailable/exit).
    pub fn clear_active_server(&mut self, language_id: &str) {
        self.active_servers.remove(language_id);
    }

    /// Mark a server unavailable (missing binary) or crashed (unexpected exit).
    pub fn set_server_status(&mut self, language_id: String, status: LspServerStatus) {
        if status != LspServerStatus::Ready {
            self.active_servers.remove(&language_id);
        }
        self.server_statuses.insert(language_id, status);
    }

    /// Current status for `language_id`.
    pub fn server_status(&self, language_id: &str) -> Option<LspServerStatus> {
        self.server_statuses.get(language_id).copied()
    }

    /// Server name for `language_id`, if any.
    pub fn active_server(&self, language_id: &str) -> Option<&String> {
        self.active_servers.get(language_id)
    }
}
