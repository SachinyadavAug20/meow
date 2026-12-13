pub mod go;
pub mod json;
pub mod markdown;
pub mod python;
pub mod rust;
pub mod toml;
pub mod ts_js;

use crate::Language;

/// A single syntax highlight token kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TokenKind {
    #[default]
    Plain,
    Keyword,
    Type,
    Function,
    String,
    Number,
    Comment,
    Operator,
    Punctuation,
    Property,
    Macro,
    Constant,
    Heading,
    Section,
}

/// A highlighted span within a line of text.
///
/// `start_byte` and `end_byte` are byte offsets into the line string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub kind: TokenKind,
}

impl HighlightSpan {
    pub fn new(start_byte: usize, end_byte: usize, kind: TokenKind) -> Self {
        Self {
            start_byte,
            end_byte,
            kind,
        }
    }
}

/// Trait for syntax highlighting a single line of text.
pub trait SyntaxHighlighter: Send + Sync {
    /// Returns the list of highlight spans for `line` (language-specific).
    fn highlight_line(&self, lang: Language, line: &str) -> Vec<HighlightSpan>;
}

/// Fast, native, zero-dependency syntax highlighter.
///
/// Tokenizes Rust, TOML, TypeScript/JavaScript, Python, Go, JSON, and Markdown
/// using simple deterministic scanning. No external tree-sitter or C toolchain
/// required, keeping the binary small and build times fast.
pub struct NativeHighlighter;

impl Default for NativeHighlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeHighlighter {
    pub fn new() -> Self {
        Self
    }
}

impl SyntaxHighlighter for NativeHighlighter {
    fn highlight_line(&self, lang: Language, line: &str) -> Vec<HighlightSpan> {
        match lang {
            Language::Rust => rust::highlight(line),
            Language::Toml => toml::highlight(line),
            Language::TypeScript | Language::JavaScript => ts_js::highlight(line),
            Language::Python => python::highlight(line),
            Language::Go => go::highlight(line),
            Language::Json => json::highlight(line),
            Language::Markdown => markdown::highlight(line),
            Language::PlainText => vec![],
        }
    }
}

fn push(spans: &mut Vec<HighlightSpan>, start: usize, end: usize, kind: TokenKind) {
    if end > start {
        spans.push(HighlightSpan::new(start, end, kind));
    }
}

pub(crate) fn is_ident_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

pub(crate) fn is_ident_cont(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}
