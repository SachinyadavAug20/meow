//! Language-specific symbol extractors for Go, C/C++, and Markdown.
//!
//! These reuse the shared helpers (`identifier`, `strip_prefixes`,
//! `take_after`) defined in [`crate::symbols`].

use crate::symbols::{DocumentSymbol, SymbolKind, identifier, strip_prefixes, take_after};

/// Go: `func`, `type`.
pub(crate) fn extract_go(line: &str, line_idx: usize) -> Option<DocumentSymbol> {
    let s = line.trim_start();
    if s.starts_with("//") {
        return None;
    }
    let body = strip_prefixes(s);
    if let Some(name) = take_after(body, "func ") {
        return Some(DocumentSymbol {
            name: go_func_name(name),
            kind: SymbolKind::Function,
            line: line_idx,
        });
    }
    if let Some(name) = take_after(body, "type ") {
        return Some(DocumentSymbol {
            name: identifier(name),
            kind: SymbolKind::Struct,
            line: line_idx,
        });
    }
    None
}

/// C / C++: `struct`, `class`, `enum`.
pub(crate) fn extract_c_cpp(line: &str, line_idx: usize) -> Option<DocumentSymbol> {
    let s = line.trim_start();
    if s.starts_with("//") || s.starts_with("/*") || s.starts_with("#") {
        return None;
    }
    let body = strip_prefixes(s);
    for (kw, kind) in [
        ("struct ", SymbolKind::Struct),
        ("class ", SymbolKind::Class),
        ("enum ", SymbolKind::Enum),
    ] {
        if let Some(name) = take_after(body, kw) {
            return Some(DocumentSymbol {
                name: identifier(name),
                kind,
                line: line_idx,
            });
        }
    }
    None
}

/// Markdown: `#` through `####` headings.
pub(crate) fn extract_markdown(line: &str, line_idx: usize) -> Option<DocumentSymbol> {
    let s = line.trim_start();
    let level = s.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &s[level..];
    if rest.is_empty() || !rest.starts_with(' ') {
        return None;
    }
    let name = rest.trim_start();
    Some(DocumentSymbol {
        name: name.to_string(),
        kind: SymbolKind::Heading,
        line: line_idx,
    })
}

/// Go function name: strip a leading receiver `(recv Type)` if present.
pub(crate) fn go_func_name(s: &str) -> String {
    let s = s.trim_start();
    if s.starts_with('(')
        && let Some(rest) = s.split(')').nth(1)
    {
        return identifier(rest.trim_start());
    }
    identifier(s)
}
