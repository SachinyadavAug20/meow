//! Operator and preprocessor-directive constants for the generic tokenizer.
//!
//! Extracted from `generic.rs` to keep that module under the LOC cap.

use crate::syntax::{HighlightSpan, LangSpec, TokenKind, is_ident_cont, push};

/// Multi-character C/C++ operators matched greedily (longest first).
/// Order matters: longer operators must come before shorter prefixes
/// (e.g. `<<` before `<`, `>=` before `>`).
pub(crate) const CPP_OPERATORS: &[&str] = &[
    "<<=", ">>=", "<<", ">>", "::", "->", "&&", "||", "==", "!=", "<=", ">=",
];

/// Preprocessor directives highlighted as `TokenKind::Macro`.
pub(crate) const PREPROCESSOR_DIRECTIVES: &[&str] = &[
    "include", "define", "ifdef", "ifndef", "if", "else", "elif", "endif", "pragma", "undef",
    "line", "error", "warning",
];

/// Check if position `idx` starts a multi-char operator, return operator
/// length in chars.
pub(crate) fn operator_len(chars: &[(usize, char)], idx: usize) -> Option<usize> {
    for op in CPP_OPERATORS {
        let mut matched = true;
        let mut k = idx;
        for oc in op.chars() {
            if k >= chars.len() || chars[k].1 != oc {
                matched = false;
                break;
            }
            k += 1;
        }
        if matched {
            return Some(k - idx);
        }
    }
    None
}

/// Returns the exclusive byte end of the consumed range `[start_idx..j)`.
pub(crate) fn byte_end_of(chars: &[(usize, char)], j: usize, bytes_len: usize) -> usize {
    if j >= chars.len() {
        bytes_len
    } else {
        chars[j].0
    }
}

/// Keyword match honoring `case_insensitive_keywords`.
pub(crate) fn is_kw(word: &str, spec: LangSpec) -> bool {
    if spec.case_insensitive_keywords {
        spec.keywords.iter().any(|kw| kw.eq_ignore_ascii_case(word))
    } else {
        spec.keywords.contains(&word)
    }
}

/// Try to match a preprocessor directive at line start (`#include`, `#define`, …).
/// Returns `Some(new_idx)` if a directive was matched and consumed, `None` otherwise.
pub(crate) fn try_preprocessor(
    line: &str,
    chars: &[(usize, char)],
    mut idx: usize,
    n: usize,
    bytes_len: usize,
    spans: &mut Vec<HighlightSpan>,
) -> Option<usize> {
    if idx != 0 || chars[idx].1 != '#' {
        return None;
    }
    let i = chars[idx].0;
    let mut j = idx + 1;
    // Skip whitespace after #
    while j < n && chars[j].1.is_ascii_whitespace() {
        j += 1;
    }
    let dir_start = j;
    // No directive characters after `#` (e.g. bare `#` or `# ` at EOL).
    if dir_start >= n {
        return None;
    }
    while j < n && (is_ident_cont(chars[j].1) || chars[j].1 == '_') {
        j += 1;
    }
    let directive = &line[chars[dir_start].0..byte_end_of(chars, j, bytes_len)];
    if !PREPROCESSOR_DIRECTIVES.contains(&directive) {
        return None;
    }
    // #directive → Macro
    push(spans, i, byte_end_of(chars, j, bytes_len), TokenKind::Macro);
    idx = j;
    // After the directive, handle <...> or "..." as String.
    while j < n && chars[j].1.is_ascii_whitespace() {
        j += 1;
    }
    if j < n && (chars[j].1 == '<' || chars[j].1 == '"') {
        let close = if chars[j].1 == '<' { '>' } else { '"' };
        let mut k = j + 1;
        while k < n && chars[k].1 != close {
            k += 1;
        }
        if k < n {
            push(
                spans,
                chars[j].0,
                byte_end_of(chars, k + 1, bytes_len),
                TokenKind::String,
            );
            idx = k + 1;
        } else {
            push(spans, chars[j].0, bytes_len, TokenKind::String);
            idx = n;
        }
    }
    Some(idx)
}
