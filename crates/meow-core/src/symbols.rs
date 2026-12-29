//! Pure-Rust symbol extractor for the Go-to-Symbol sheet.
//!
//! Single-pass line scanner that recognises declarations in Rust, JS/TS,
//! Python, Go, C/C++, and Markdown headings. Zero dependencies — no tree
//! sitter, no LSP. Returns `DocumentSymbol`s with 0-based line numbers.

use crate::language::Language;

/// Kind of a extracted symbol, with a two-character badge for the picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    Function,
    Struct,
    Enum,
    Trait,
    Impl,
    Mod,
    Class,
    Interface,
    Const,
    Heading,
}

impl SymbolKind {
    /// Two-character badge rendered in the symbol picker (e.g. `"fn"`, `"st"`).
    pub fn badge(self) -> &'static str {
        match self {
            SymbolKind::Function => "fn",
            SymbolKind::Struct => "st",
            SymbolKind::Enum => "en",
            SymbolKind::Trait => "tr",
            SymbolKind::Impl => "im",
            SymbolKind::Mod => "mo",
            SymbolKind::Class => "cl",
            SymbolKind::Interface => "if",
            SymbolKind::Const => "co",
            SymbolKind::Heading => "h#",
        }
    }
}

/// One extracted symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSymbol {
    pub name: String,
    pub kind: SymbolKind,
    /// 0-based line index of the symbol's declaration.
    pub line: usize,
}

/// Extract symbols from `text` for the given `language`.
///
/// A fast single-pass line scan: each line is checked once against the
/// language's declaration keywords. Returns symbols in document order.
pub fn extract_symbols(text: &str, language: Language) -> Vec<DocumentSymbol> {
    let mut out: Vec<DocumentSymbol> = Vec::new();
    for (idx, line) in text.split('\n').enumerate() {
        if let Some(sym) = extract_line(line, language, idx) {
            out.push(sym);
        }
    }
    out
}

/// Extract at most one symbol from a single line.
fn extract_line(line: &str, language: Language, line_idx: usize) -> Option<DocumentSymbol> {
    let trimmed = line.trim_start();
    // Skip comments / blank lines where cheap.
    if trimmed.is_empty() {
        return None;
    }
    match language {
        Language::Rust => extract_rust(trimmed, line_idx),
        Language::TypeScript | Language::JavaScript => extract_ts_js(trimmed, line_idx),
        Language::Python => extract_python(trimmed, line_idx),
        Language::Go => crate::symbols_lang::extract_go(trimmed, line_idx),
        Language::C | Language::Cpp => crate::symbols_lang::extract_c_cpp(trimmed, line_idx),
        Language::Markdown => crate::symbols_lang::extract_markdown(trimmed, line_idx),
        _ => None,
    }
}

/// Rust: `fn`, `struct`, `enum`, `trait`, `impl`, `const`/`static`.
fn extract_rust(line: &str, line_idx: usize) -> Option<DocumentSymbol> {
    let s = line.trim_start();
    // Skip attribute lines and comments.
    if s.starts_with('#') || s.starts_with("//") {
        return None;
    }
    // `pub ` / `pub(crate) ` / `async ` / `unsafe ` prefixes.
    let body = strip_prefixes(s);
    if let Some(name) = take_after(body, "fn ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Function,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "struct ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Struct,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "enum ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Enum,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "trait ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Trait,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "impl ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Impl,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "mod ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Mod,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "const ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Const,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "static ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Const,
            line: line_idx,
        });
    }
    None
}

/// TypeScript / JavaScript: `function`, `class`, `interface`, `type`,
/// `const x =` / `let x =` / `var x =`.
fn extract_ts_js(line: &str, line_idx: usize) -> Option<DocumentSymbol> {
    let s = line.trim_start();
    if s.starts_with("//") || s.starts_with("/*") || s.starts_with("*") {
        return None;
    }
    let body = strip_prefixes(s);
    if let Some(name) = take_after(body, "function ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Function,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "class ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Class,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "interface ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Interface,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "type ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Interface, // type alias → interface-ish
            line: line_idx,
        });
    }
    for kw in ["const ", "let ", "var "] {
        if let Some(rest) = take_after(body, kw) {
            let name = identifier(rest);
            let after = rest[name.len()..].trim_start();
            if !name.is_empty() && (after.starts_with('=') || after.starts_with(':')) {
                return Some(DocumentSymbol {
                    name,
                    kind: SymbolKind::Const,
                    line: line_idx,
                });
            }
        }
    }
    None
}

/// Python: `def`, `class`.
fn extract_python(line: &str, line_idx: usize) -> Option<DocumentSymbol> {
    let s = line.trim_start();
    if s.starts_with('#') {
        return None;
    }
    let body = strip_prefixes(s);
    if let Some(name) = take_after(body, "def ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Function,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "class ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Class,
            line: line_idx,
        });
    }
    None
}

/// Strip leading modifiers (`pub`, `pub(crate)`, `async`, `unsafe`, `static`,
/// `extern`, `virtual`, `export`, `default`) so the keyword is at the front.
///
/// `pub(in crate::foo)` is handled by scanning to the matching `)` and
/// advancing past it, so the `)` does not leak into the symbol name.
pub(crate) fn strip_prefixes(s: &str) -> &str {
    let mut s = s;
    loop {
        let trimmed = s.trim_start();
        if let Some(rest) = trimmed.strip_prefix("pub ") {
            s = rest;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("pub(crate) ") {
            s = rest;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("pub(super) ") {
            s = rest;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("pub(in ") {
            // Find the matching closing paren and advance past it.
            if let Some(paren_end) = rest.find(')') {
                s = &rest[paren_end + 1..];
            } else {
                s = rest;
            }
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("async ")
            .or_else(|| trimmed.strip_prefix("unsafe "))
            .or_else(|| trimmed.strip_prefix("extern "))
            .or_else(|| trimmed.strip_prefix("static "))
            .or_else(|| trimmed.strip_prefix("virtual "))
            .or_else(|| trimmed.strip_prefix("export "))
            .or_else(|| trimmed.strip_prefix("default "))
        {
            s = rest;
            continue;
        }
        return trimmed;
    }
}

/// If `s` starts with `prefix`, return the remainder; otherwise `None`.
pub(crate) fn take_after<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.strip_prefix(prefix)
}

/// Take the leading identifier token (letters, digits, `_`, `$`) up to the
/// first ` `, `(`, `<`, `:`, `{`, or newline.
pub(crate) fn identifier(s: &str) -> String {
    let end = s
        .find(|c: char| !c.is_alphanumeric() && c != '_' && c != '$')
        .unwrap_or(s.len());
    s[..end].trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_mod_symbol() {
        let text = "mod foo {\n    mod bar {}\n}\nfn baz() {}\n";
        let syms = extract_symbols(text, Language::Rust);
        let names: Vec<(usize, &str)> = syms.iter().map(|s| (s.line, s.name.as_str())).collect();
        assert_eq!(names, vec![(0, "foo"), (1, "bar"), (3, "baz")]);
    }
}
