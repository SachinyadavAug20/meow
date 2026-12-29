//! Pure-Rust breadcrumb and enclosing-symbol resolver.
//!
//! Zero `gpui` — pure string/line analysis so it can be unit-tested directly.
//! Used by the breadcrumbs bar (meow-ui) and the Luna +Sym context pill.

use crate::language::Language;
use crate::symbols::{SymbolKind, extract_symbols};

/// An enclosing symbol found at or above a cursor line, with its block span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnclosingSymbol {
    pub name: String,
    pub kind: &'static str,
    /// 0-indexed inclusive start line of the symbol's block.
    pub start_line: usize,
    /// 0-indexed inclusive end line of the symbol's block.
    pub end_line: usize,
}

/// Languages that use `{}` braces to delimit blocks.
const BRACE_LANGS: &[Language] = &[
    Language::Rust,
    Language::C,
    Language::Cpp,
    Language::CSharp,
    Language::Java,
    Language::Kotlin,
    Language::Swift,
    Language::Zig,
    Language::Dart,
    Language::Scala,
    Language::Go,
    Language::TypeScript,
    Language::JavaScript,
    Language::Json,
    Language::Css,
    Language::Scss,
    Language::Php,
];

/// Languages that use indentation to delimit blocks.
const INDENT_LANGS: &[Language] = &[
    Language::Python,
    Language::Yaml,
    Language::Nix,
    Language::Terraform,
];

/// Split a workspace-relative path into clean segments.
///
/// Handles both `/` and `\` separators, dropping empty segments (leading,
/// trailing, and duplicate separators).
pub fn path_segments(rel_path: &str) -> Vec<String> {
    rel_path
        .replace('\\', "/")
        .split('/')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

/// Find the enclosing symbol at `cursor_line` in `text` for `language`.
///
/// Returns the innermost (most recently declared) symbol whose block span
/// contains `cursor_line`. The block span is computed via brace depth for
/// C-like languages, indentation for Python/YAML, and next same-or-higher
/// heading for Markdown. Never panics on partial or malformed code.
pub fn find_enclosing_symbol(
    text: &str,
    lang: Language,
    cursor_line: usize,
) -> Option<EnclosingSymbol> {
    let lines: Vec<&str> = text.split('\n').collect();
    let symbols = extract_symbols(text, lang);

    // Candidate symbols declared at or above the cursor line.
    let mut best: Option<EnclosingSymbol> = None;
    for sym in &symbols {
        if sym.line > cursor_line {
            continue;
        }
        let kind_str = symbol_kind_str(sym.kind);
        // Only symbols that open a multi-line block (fn, class, impl, …) get
        // a block span; single declarations (const, let, var) end on their own
        // line so they never swallow a later cursor position.
        let end_line = if is_block_opener(sym.kind) {
            compute_block_end(&lines, lang, sym.line)
        } else {
            sym.line
        };
        if end_line < cursor_line {
            continue;
        }
        let candidate = EnclosingSymbol {
            name: sym.name.clone(),
            kind: kind_str,
            start_line: sym.line,
            end_line,
        };
        // Keep the innermost: the candidate with the latest start_line.
        if best
            .as_ref()
            .is_none_or(|b| candidate.start_line >= b.start_line)
        {
            best = Some(candidate);
        }
    }
    best
}

/// Compute the inclusive end line of the block opened at `decl_line`.
fn compute_block_end(lines: &[&str], lang: Language, decl_line: usize) -> usize {
    if BRACE_LANGS.contains(&lang) {
        compute_brace_block_end(lines, decl_line)
    } else if INDENT_LANGS.contains(&lang) {
        compute_indent_block_end(lines, decl_line)
    } else if lang == Language::Markdown {
        compute_markdown_block_end(lines, decl_line)
    } else {
        // Default: treat the declaration as a single-line block.
        decl_line
    }
}

/// Brace-depth scan: find where the block opened at `decl_line` closes.
#[allow(clippy::collapsible_match)]
fn compute_brace_block_end(lines: &[&str], decl_line: usize) -> usize {
    let mut depth: isize = 0;
    let mut started = false;
    for (offset, line) in lines[decl_line..].iter().enumerate() {
        let i = decl_line + offset;
        for ch in line.chars() {
            match ch {
                '{' => {
                    if !started {
                        started = true;
                        depth = 1;
                    } else {
                        depth += 1;
                    }
                }
                '}' => {
                    if started && depth == 1 {
                        return i;
                    }
                    if started {
                        depth -= 1;
                    }
                }
                _ => {}
            }
        }
    }
    // No closing brace found — block runs to end of file.
    lines.len().saturating_sub(1)
}

/// Indentation scan: find where the indented block ends.
fn compute_indent_block_end(lines: &[&str], decl_line: usize) -> usize {
    let base_indent = indent_level(lines[decl_line]);
    let mut end = decl_line;
    for (offset, line) in lines[decl_line + 1..].iter().enumerate() {
        let i = decl_line + 1 + offset;
        if line.trim().is_empty() {
            // Blank line inside a block — keep scanning.
            end = i;
            continue;
        }
        let indent = indent_level(line);
        if indent <= base_indent {
            break;
        }
        end = i;
    }
    end
}

/// Markdown scan: find where the section ends (next same-or-higher heading).
fn compute_markdown_block_end(lines: &[&str], decl_line: usize) -> usize {
    let base_level = heading_level(lines[decl_line]);
    if base_level == 0 {
        return decl_line;
    }
    let mut end = decl_line;
    for (offset, line) in lines[decl_line + 1..].iter().enumerate() {
        let i = decl_line + 1 + offset;
        let level = heading_level(line);
        if level > 0 && level <= base_level {
            break;
        }
        end = i;
    }
    end
}

/// Leading whitespace indentation level (count of leading spaces, tabs count as 4).
fn indent_level(line: &str) -> usize {
    let mut n = 0;
    for ch in line.chars() {
        match ch {
            ' ' => n += 1,
            '\t' => n += 4,
            _ => break,
        }
    }
    n
}

/// Markdown heading level (1-6), or 0 if not a heading.
///
/// Requires whitespace after the `#` run (`# foo` is a heading; `#foo` is not).
fn heading_level(line: &str) -> usize {
    let trimmed = line.trim_start();
    let mut level = 0;
    for ch in trimmed.chars() {
        if ch == '#' {
            level += 1;
        } else {
            break;
        }
    }
    if level > 0 && level <= 6 {
        // Must be followed by whitespace to be a real heading.
        let rest = &trimmed[level..];
        if rest.chars().next().is_some_and(|c| c.is_whitespace()) {
            return level;
        }
    }
    0
}

/// Kind string for a symbol, used in breadcrumbs + Luna pill labels.
fn symbol_kind_str(kind: SymbolKind) -> &'static str {
    match kind {
        SymbolKind::Function => "fn",
        SymbolKind::Struct => "struct",
        SymbolKind::Enum => "enum",
        SymbolKind::Trait => "trait",
        SymbolKind::Impl => "impl",
        SymbolKind::Mod => "mod",
        SymbolKind::Class => "class",
        SymbolKind::Interface => "interface",
        SymbolKind::Const => "const",
        SymbolKind::Heading => "heading",
    }
}

/// Returns `true` for symbol kinds that open a multi-line block whose end is
/// found by brace/indent/heading scanning. Single-line declarations (`const`,
/// `let`, `var`) are not block openers.
fn is_block_opener(kind: SymbolKind) -> bool {
    matches!(
        kind,
        SymbolKind::Function
            | SymbolKind::Class
            | SymbolKind::Impl
            | SymbolKind::Trait
            | SymbolKind::Struct
            | SymbolKind::Enum
            | SymbolKind::Interface
            | SymbolKind::Heading
            | SymbolKind::Mod
    )
}

/// Extract the symbol body lines `start_line..=end_line`, capped at `max_lines`.
///
/// Appends a `// … truncated` marker when the block exceeds `max_lines`.
pub fn extract_symbol_slice(text: &str, sym: &EnclosingSymbol, max_lines: usize) -> String {
    if max_lines == 0 {
        return String::new();
    }
    let lines: Vec<&str> = text.split('\n').collect();
    let start = sym.start_line;
    let total = sym.end_line.saturating_sub(start) + 1;
    let end = (start + max_lines - 1)
        .min(sym.end_line)
        .min(lines.len().saturating_sub(1));
    let mut result: Vec<String> = Vec::with_capacity(max_lines);
    for i in start..=end {
        if i < lines.len() {
            result.push(lines[i].to_string());
        }
    }
    if total > max_lines {
        result.push("// … truncated".to_string());
    }
    result.join("\n")
}
