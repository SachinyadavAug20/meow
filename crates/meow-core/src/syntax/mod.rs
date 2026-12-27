pub mod c_cpp_specs;
pub mod csharp_java_specs;
pub mod css_scss;
pub mod dart_scala_specs;
pub mod diff;
pub mod docker_makefile;
pub mod elixir_haskell_r_julia_specs;
pub mod generic;
pub mod generic_ops;
pub mod go;
pub mod json;
pub mod kotlin_swift_zig_specs;
pub mod lang_specs;
pub mod markdown;
pub mod markdown_inline;
pub mod markup;
pub mod python;
pub mod ruby_php_lua_specs;
pub mod rust;
pub mod shell_docker_makefile_nix_terraform_graphql_env_wasm_specs;
pub mod sql_yaml_specs;
pub mod styles_config;
pub mod toml;
pub mod ts_js;
pub mod yaml_env;

use crate::Language;

/// Configuration for one language family used by `generic::highlight`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LangSpec {
    /// Single-line comment prefix (e.g. `//`, `#`, `--`). `None` = no line comments.
    pub line_comment: Option<&'static str>,
    /// Block comment start/end (e.g. `/*`/`*/`). `None` = no block comments.
    pub block_comment: Option<(&'static str, &'static str)>,
    /// Hash-style comments (`#` to EOL), independent of `line_comment`.
    pub hash_comment: bool,
    /// Keywords (case-sensitive unless `case_insensitive_keywords`).
    pub keywords: &'static [&'static str],
    /// Types / builtins highlighted as `TokenKind::Type`.
    pub types: &'static [&'static str],
    /// Case-insensitive keyword matching (e.g. SQL).
    pub case_insensitive_keywords: bool,
    /// Backtick strings (e.g. shell, JS template literals).
    pub tick_strings: bool,
}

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
/// Tokenizes Rust, TOML, TypeScript/JavaScript, Python, Go, JSON, Markdown,
/// CSS/SCSS/YAML/Env/Dockerfile/Makefile, HTML/XML/Vue/Svelte, and 20+
/// additional languages using simple deterministic scanning. No external
/// tree-sitter or C toolchain required, keeping the binary small and build
/// times fast.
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

/// Lines longer than this are rendered as plain text (no highlighting) to
/// avoid quadratic tokenization on minified/single-line files.
pub(crate) const MAX_HIGHLIGHT_LINE_LEN: usize = 10_000;

impl SyntaxHighlighter for NativeHighlighter {
    fn highlight_line(&self, lang: Language, line: &str) -> Vec<HighlightSpan> {
        // Fallback to plain text for extremely long lines to avoid stalling
        // the render thread on minified or machine-generated files.
        if line.len() > MAX_HIGHLIGHT_LINE_LEN {
            return Vec::new();
        }
        match lang {
            // --- Existing dedicated tokenizers ---
            Language::Rust => rust::highlight(line),
            Language::Toml => toml::highlight(line),
            Language::TypeScript | Language::JavaScript => ts_js::highlight(line),
            Language::Python => python::highlight(line),
            Language::Go => go::highlight(line),
            Language::Json => json::highlight(line),
            Language::Markdown => markdown::highlight(line),
            // --- New markup ---
            Language::Html | Language::Xml | Language::Vue | Language::Svelte => {
                markup::highlight(line)
            }
            // --- New styles & config ---
            Language::Css | Language::Scss => styles_config::highlight_css(line),
            Language::Yaml => styles_config::highlight_yaml(line),
            Language::Env => styles_config::highlight_env(line),
            Language::Dockerfile => styles_config::highlight_dockerfile(line),
            Language::Makefile => styles_config::highlight_makefile(line),
            Language::Diff => diff::highlight(line),
            // --- Generic data-driven tokenizers ---
            _ => generic::highlight_generic(line, lang).unwrap_or_default(),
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

#[cfg(test)]
mod markdown_spec;

#[cfg(test)]
mod generic_tests;

#[cfg(test)]
mod generic_ops_tests;
