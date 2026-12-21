//! Pure `LspState` owned by `EditorSession`.
//!
//! Zero IO, zero threads, zero `gpui`/`meow-lsp`/`tokio` dependencies. Holds
//! the diagnostics store, hover card state, the path-aware jumplist, active
//! server status, and the pending-LSP-action mailbox. The UI layer owns the
//! `LspManager` and drives it from here.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::lsp_diagnostics::HoverPopupState;
pub use crate::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic};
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
            CompletionKind::Field => "f",
            CompletionKind::Keyword => "kw",
            CompletionKind::Module => "mod",
            CompletionKind::Snippet => "snip",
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

    /// Record that a server is ready for `language_id`.
    pub fn set_active_server(&mut self, language_id: String, server_name: String) {
        self.active_servers.insert(language_id, server_name);
    }

    /// Clear the active server for `language_id` (e.g. on exit).
    pub fn clear_active_server(&mut self, language_id: &str) {
        self.active_servers.remove(language_id);
    }

    /// Server name for `language_id`, if any.
    pub fn active_server(&self, language_id: &str) -> Option<&String> {
        self.active_servers.get(language_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diag(line: usize, col: usize, severity: DiagnosticSeverity) -> EngineDiagnostic {
        EngineDiagnostic {
            line,
            start_col: col,
            end_col: col + 3,
            severity,
            message: "diagnostic".to_string(),
            source: None,
        }
    }

    #[test]
    fn counts_for_errors_and_warnings() {
        let mut state = LspState::default();
        let path = PathBuf::from("/tmp/foo.rs");
        state.set_diagnostics(
            path.clone(),
            vec![
                diag(0, 0, DiagnosticSeverity::Error),
                diag(1, 0, DiagnosticSeverity::Error),
                diag(2, 0, DiagnosticSeverity::Warning),
                diag(3, 0, DiagnosticSeverity::Info),
            ],
        );
        let (e, w) = state.counts_for(&path);
        assert_eq!(e, 2);
        assert_eq!(w, 1);
        assert_eq!(state.counts_for(&PathBuf::from("/tmp/missing.rs")), (0, 0));
    }

    #[test]
    fn diagnostics_at_line() {
        let mut state = LspState::default();
        let path = PathBuf::from("/tmp/foo.rs");
        state.set_diagnostics(
            path.clone(),
            vec![
                diag(0, 0, DiagnosticSeverity::Error),
                diag(0, 5, DiagnosticSeverity::Warning),
            ],
        );
        let line_diags = state.diagnostics_at_line(&path, 0);
        assert_eq!(line_diags.len(), 2);
        assert!(state.diagnostics_at_line(&path, 1).is_empty());
    }

    #[test]
    fn next_diagnostic_wraps_around() {
        let mut state = LspState::default();
        let path = PathBuf::from("/tmp/foo.rs");
        state.set_diagnostics(
            path.clone(),
            vec![
                diag(0, 0, DiagnosticSeverity::Error),
                diag(5, 0, DiagnosticSeverity::Error),
            ],
        );
        assert_eq!(state.next_diagnostic(&path, 0, 0), Some((5, 0)));
        assert_eq!(state.next_diagnostic(&path, 5, 0), Some((0, 0)));
    }

    #[test]
    fn prev_diagnostic_wraps_around() {
        let mut state = LspState::default();
        let path = PathBuf::from("/tmp/foo.rs");
        state.set_diagnostics(
            path.clone(),
            vec![
                diag(0, 0, DiagnosticSeverity::Error),
                diag(5, 0, DiagnosticSeverity::Error),
            ],
        );
        assert_eq!(state.prev_diagnostic(&path, 5, 0), Some((0, 0)));
        assert_eq!(state.prev_diagnostic(&path, 0, 0), Some((5, 0)));
    }

    #[test]
    fn hover_show_and_dismiss() {
        let mut state = LspState::default();
        state.show_hover("# Foo".to_string(), vec!["unused".to_string()], 2, 3);
        assert!(state.hover.as_ref().unwrap().is_open());
        state.dismiss_hover();
        assert!(state.hover.is_none());
    }

    #[test]
    fn active_server_get_clear() {
        let mut state = LspState::default();
        state.set_active_server("rust".to_string(), "rust-analyzer".to_string());
        assert_eq!(
            state.active_server("rust").map(|s| s.as_str()),
            Some("rust-analyzer")
        );
        state.clear_active_server("rust");
        assert!(state.active_server("rust").is_none());
    }
}
