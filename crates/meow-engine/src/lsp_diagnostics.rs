//! Diagnostic severity, per-line diagnostics, and hover-card state.
//! Zero IO, zero threads, zero `gpui`/`meow-lsp` dependencies.

use std::path::PathBuf;

/// Severity of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum DiagnosticSeverity {
    #[default]
    Hint,
    Info,
    Warning,
    Error,
}

/// A diagnostic attached to a specific line/range of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineDiagnostic {
    pub line: usize,
    pub start_col: usize,
    pub end_col: usize,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub source: Option<String>,
}

/// State of the floating hover card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoverPopupState {
    pub markdown: String,
    /// Line-level diagnostics to show at the top of the card.
    pub diagnostics: Vec<String>,
    pub anchor_line: usize,
    pub anchor_col: usize,
}

impl HoverPopupState {
    pub fn is_open(&self) -> bool {
        !self.markdown.is_empty() || !self.diagnostics.is_empty()
    }
}

/// A path used as a key into the diagnostics `HashMap`.
pub type DiagnosticPath = PathBuf;

/// Live lifecycle status of a per-language LSP server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LspServerStatus {
    Starting,
    Ready,
    Unavailable,
    Crashed,
}

#[cfg(test)]
mod tests {
    use crate::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic, LspServerStatus};
    use crate::lsp_state::LspState;
    use std::path::PathBuf;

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
        assert_eq!(state.counts_for(&path), (2, 1));
        assert_eq!(state.counts_for(&PathBuf::from("/tmp/missing.rs")), (0, 0));
    }

    #[test]
    fn diagnostics_at_line_and_navigation_wrap() {
        let mut state = LspState::default();
        let path = PathBuf::from("/tmp/foo.rs");
        state.set_diagnostics(
            path.clone(),
            vec![
                diag(0, 0, DiagnosticSeverity::Error),
                diag(5, 0, DiagnosticSeverity::Warning),
            ],
        );
        assert_eq!(state.diagnostics_at_line(&path, 0).len(), 1);
        assert!(state.diagnostics_at_line(&path, 1).is_empty());
        assert_eq!(state.next_diagnostic(&path, 0, 0), Some((5, 0)));
        assert_eq!(state.next_diagnostic(&path, 5, 0), Some((0, 0)));
        assert_eq!(state.prev_diagnostic(&path, 5, 0), Some((0, 0)));
        assert_eq!(state.prev_diagnostic(&path, 0, 0), Some((5, 0)));
    }

    #[test]
    fn hover_and_server_status_lifecycle() {
        let mut state = LspState::default();
        state.show_hover("# Foo".to_string(), vec!["unused".to_string()], 2, 3);
        assert!(state.hover.as_ref().unwrap().is_open());
        state.dismiss_hover();
        assert!(state.hover.is_none());

        state.set_server_starting("rust".to_string());
        assert_eq!(state.server_status("rust"), Some(LspServerStatus::Starting));
        state.set_active_server("rust".to_string(), "rust-analyzer".to_string());
        assert_eq!(state.server_status("rust"), Some(LspServerStatus::Ready));
        assert_eq!(
            state.active_server("rust").map(|s| s.as_str()),
            Some("rust-analyzer")
        );
        state.set_server_status("rust".to_string(), LspServerStatus::Crashed);
        assert!(state.active_server("rust").is_none());
        assert_eq!(state.server_status("rust"), Some(LspServerStatus::Crashed));
    }
}
