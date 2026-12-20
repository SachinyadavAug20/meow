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
