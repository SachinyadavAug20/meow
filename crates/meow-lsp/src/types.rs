//! meow-native LSP domain types.
//!
//! Decouples downstream `meow-engine`/`meow-ui` from raw `lsp_types` verbosity.
//! All positions are 0-based. `LspPosition.col` is a UTF-16 code-unit column
//! to match the LSP wire format; helpers convert to/from Rust `char` columns.

use std::collections::HashMap;
use std::path::PathBuf;

/// A position in a document: 0-based line and UTF-16 code-unit column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LspPosition {
    pub line: u32,
    pub col: u32, // UTF-16 code units (LSP wire format)
}

impl LspPosition {
    pub fn new(line: u32, col: u32) -> Self {
        Self { line, col }
    }

    pub fn origin() -> Self {
        Self { line: 0, col: 0 }
    }
}

/// A range between two positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LspRange {
    pub start: LspPosition,
    pub end: LspPosition,
}

impl LspRange {
    pub fn new(start: LspPosition, end: LspPosition) -> Self {
        Self { start, end }
    }

    /// True if `pos` lies within this range (inclusive of start, exclusive of end).
    pub fn contains(&self, pos: LspPosition) -> bool {
        if pos.line < self.start.line || pos.line > self.end.line {
            return false;
        }
        if pos.line == self.start.line && pos.col < self.start.col {
            return false;
        }
        if pos.line == self.end.line && pos.col >= self.end.col {
            return false;
        }
        true
    }
}

/// Severity of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DiagnosticSeverity {
    #[default]
    Error,
    Warning,
    Info,
    Hint,
}

impl DiagnosticSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiagnosticSeverity::Error => "Error",
            DiagnosticSeverity::Warning => "Warning",
            DiagnosticSeverity::Info => "Info",
            DiagnosticSeverity::Hint => "Hint",
        }
    }
}

/// A diagnostic reported by a language server.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LspDiagnostic {
    pub range: LspRange,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub source: Option<String>,
    pub code: Option<String>,
}

/// Kind of a completion item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompletionKind {
    Function,
    Method,
    Struct,
    Enum,
    Variable,
    Field,
    Keyword,
    Module,
    Snippet,
    Text,
    Other,
}

impl CompletionKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            CompletionKind::Function => "Function",
            CompletionKind::Method => "Method",
            CompletionKind::Struct => "Struct",
            CompletionKind::Enum => "Enum",
            CompletionKind::Variable => "Variable",
            CompletionKind::Field => "Field",
            CompletionKind::Keyword => "Keyword",
            CompletionKind::Module => "Module",
            CompletionKind::Snippet => "Snippet",
            CompletionKind::Text => "Text",
            CompletionKind::Other => "Other",
        }
    }
}

/// A completion item returned to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LspCompletionItem {
    pub label: String,
    pub detail: Option<String>,
    pub documentation: Option<String>,
    pub insert_text: Option<String>,
    pub kind: CompletionKind,
    pub sort_text: Option<String>,
    pub filter_text: Option<String>,
    pub is_snippet: bool,
}

impl Default for LspCompletionItem {
    fn default() -> Self {
        Self {
            label: String::new(),
            detail: None,
            documentation: None,
            insert_text: None,
            kind: CompletionKind::Text,
            sort_text: None,
            filter_text: None,
            is_snippet: false,
        }
    }
}

/// Markdown hover contents for a symbol.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LspHover {
    pub contents_markdown: String,
    pub range: Option<LspRange>,
}

/// A location in a file on disk.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LspLocation {
    pub path: PathBuf,
    pub range: LspRange,
}

/// Inlay hint kind (engine-native).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum InlayHintKind {
    #[default]
    Type,
    Parameter,
    Text,
    EndOfLine,
}

impl InlayHintKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            InlayHintKind::Type => "Type",
            InlayHintKind::Parameter => "Parameter",
            InlayHintKind::Text => "Text",
            InlayHintKind::EndOfLine => "EndOfLine",
        }
    }
}

/// A single inlay hint returned by a language server.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LspInlayHint {
    pub range: LspRange,
    pub label: String,
    pub kind: Option<InlayHintKind>,
    pub text_edits: Vec<LspTextEdit>,
}

/// A single text edit produced by formatting or a completion.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LspTextEdit {
    pub range: LspRange,
    pub new_text: String,
}

/// Events pushed from the LSP client/manager to the UI channel.
#[derive(Debug, Clone)]
pub enum LspEvent {
    /// A language server process was spawned and is performing `initialize`.
    ServerStarting {
        language: String,
        server_name: String,
    },
    /// A language server finished initializing and is ready to serve requests.
    ServerReady {
        language: String,
        server_name: String,
    },
    /// No server binary was found on `$PATH` for this language.
    ServerUnavailable { language: String, binary: String },
    /// A language server process exited.
    ServerExited {
        language: String,
        status: Option<i32>,
    },
    /// Diagnostics for a file.
    Diagnostics {
        path: PathBuf,
        items: Vec<LspDiagnostic>,
    },
    /// Result of a hover request.
    Hover {
        request_id: u64,
        path: PathBuf,
        hover: Option<LspHover>,
    },
    /// Result of a definition request.
    Definition {
        request_id: u64,
        locations: Vec<LspLocation>,
    },
    /// Result of a completion request.
    Completion {
        request_id: u64,
        path: PathBuf,
        items: Vec<LspCompletionItem>,
        is_incomplete: bool,
    },
    /// Result of a signature-help request.
    SignatureHelp {
        request_id: u64,
        label: String,
        active_param: Option<u32>,
        docs: Option<String>,
    },
    /// Result of a formatting request.
    Formatting {
        request_id: u64,
        path: PathBuf,
        edits: Vec<LspTextEdit>,
    },
    /// Result of a rename request: a workspace edit to apply across open
    /// buffers, keyed by file path.
    WorkspaceEdit {
        changes: HashMap<PathBuf, Vec<LspTextEdit>>,
    },
    /// Result of an inlay-hint request for a file.
    InlayHint {
        request_id: u64,
        path: PathBuf,
        hints: Vec<LspInlayHint>,
    },
}
