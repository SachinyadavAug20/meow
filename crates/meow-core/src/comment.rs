//! Line-comment prefixes per language, used for toggling line comments
//! (`gcc`, `gc`, `Ctrl+/`).
//!
//! Languages without a line comment (e.g. plain text, Markdown) map to
//! `None` and cannot be toggled.

use crate::Language;

/// Returns the line-comment prefix for `language`, if any.
///
/// The returned prefix does **not** include a trailing space; callers are
/// responsible for inserting the prefix followed by a single space when
/// commenting a line, and for stripping exactly `prefix` (plus one optional
// space) when uncommenting.
pub fn comment_prefix(language: Language) -> Option<&'static str> {
    match language {
        // C-family: `//`
        Language::Rust
        | Language::TypeScript
        | Language::JavaScript
        | Language::Go
        | Language::C
        | Language::Cpp
        | Language::CSharp
        | Language::Java
        | Language::Kotlin
        | Language::Swift
        | Language::Zig
        | Language::Dart
        | Language::Scala
        | Language::Diff => Some("//"),
        // Hash-style: `#`
        Language::Python
        | Language::Toml
        | Language::Ruby
        | Language::Lua
        | Language::Elixir
        | Language::Haskell
        | Language::R
        | Language::Julia
        | Language::Yaml
        | Language::Shell
        | Language::Dockerfile
        | Language::Makefile
        | Language::Nix
        | Language::Terraform
        | Language::Env
        | Language::Wasm
        | Language::Json
        | Language::Php => Some("#"),
        // SQL: `--`
        Language::Sql => Some("--"),
        // HTML-family: `<!-- -->`
        Language::Html | Language::Xml | Language::Vue | Language::Svelte => Some("<!-- -->"),
        // CSS-family: `/* */`
        Language::Css | Language::Scss | Language::Graphql => Some("/* */"),
        // Plain text and Markdown have no line comment.
        Language::PlainText | Language::Markdown => None,
    }
}
