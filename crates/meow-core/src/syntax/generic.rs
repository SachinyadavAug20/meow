//! Data-driven generic code tokenizer for C-family, scripting, and systems
//! languages. Uses `LangSpec` from `lang_specs.rs` to drive deterministic,
//! zero-dependency scanning of comments, strings, numbers, keywords, types,
//! identifiers, function calls, attributes/decorators, and operators into
//! `HighlightSpan`s using the existing `TokenKind` variants.

use super::{HighlightSpan, LangSpec, TokenKind, is_ident_cont, is_ident_start, push};
use crate::Language;
use crate::syntax::generic_ops::{byte_end_of, is_kw, operator_len, try_preprocessor};
use crate::syntax::lang_specs::lang_spec;

/// Tokenize a single line using a `LangSpec`.
pub fn highlight_with_spec(line: &str, spec: LangSpec) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let n = chars.len();
    let bytes_len = line.len();

    let mut idx = 0;
    while idx < n {
        let prev_idx = idx;
        let (i, ch) = chars[idx];
        'scan: {
            // --- Preprocessor directive at line start (#include, #define, etc.) ---
            if let Some(new_idx) = try_preprocessor(line, &chars, idx, n, bytes_len, &mut spans) {
                idx = new_idx;
                break 'scan;
            }

            // --- Block comment: /* ... */ ---
            if let Some((start, end)) = spec.block_comment
                && line[i..].starts_with(start)
            {
                let mut j = idx + 1;
                while j < n {
                    if line[chars[j].0..].starts_with(end) {
                        push(&mut spans, i, chars[j].0 + end.len(), TokenKind::Comment);
                        idx = j + end.chars().count();
                        break 'scan;
                    }
                    j += 1;
                }
                push(&mut spans, i, bytes_len, TokenKind::Comment);
                idx = n;
                break 'scan;
            }

            // --- Line comment: // ... ---
            if let Some(prefix) = spec.line_comment
                && line[i..].starts_with(prefix)
            {
                push(&mut spans, i, bytes_len, TokenKind::Comment);
                idx = n;
                break 'scan;
            }

            // --- Hash comment: # ... ---
            if spec.hash_comment && ch == '#' {
                push(&mut spans, i, bytes_len, TokenKind::Comment);
                idx = n;
                break 'scan;
            }

            // --- Double-quoted strings ---
            if ch == '"' {
                let mut j = idx + 1;
                while j < n {
                    if chars[j].1 == '\\' {
                        j += 2;
                        continue;
                    }
                    if chars[j].1 == '"' {
                        break;
                    }
                    j += 1;
                }
                if j < n {
                    // Closing quote found: include it and advance past it.
                    let end = byte_end_of(&chars, j + 1, bytes_len);
                    push(&mut spans, i, end, TokenKind::String);
                    idx = j + 1;
                } else {
                    // Unterminated string to end of line.
                    push(&mut spans, i, bytes_len, TokenKind::String);
                    idx = n;
                }
                break 'scan;
            }

            // --- Single-quoted strings ---
            if ch == '\'' {
                let mut j = idx + 1;
                while j < n {
                    if chars[j].1 == '\\' {
                        j += 2;
                        continue;
                    }
                    if chars[j].1 == '\'' {
                        break;
                    }
                    j += 1;
                }
                if j < n {
                    let end = byte_end_of(&chars, j + 1, bytes_len);
                    push(&mut spans, i, end, TokenKind::String);
                    idx = j + 1;
                } else {
                    push(&mut spans, i, bytes_len, TokenKind::String);
                    idx = n;
                }
                break 'scan;
            }

            // --- Backtick strings ---
            if spec.tick_strings && ch == '`' {
                let mut j = idx + 1;
                while j < n {
                    if chars[j].1 == '\\' {
                        j += 2;
                        continue;
                    }
                    if chars[j].1 == '`' {
                        break;
                    }
                    j += 1;
                }
                if j < n {
                    let end = byte_end_of(&chars, j + 1, bytes_len);
                    push(&mut spans, i, end, TokenKind::String);
                    idx = j + 1;
                } else {
                    push(&mut spans, i, bytes_len, TokenKind::String);
                    idx = n;
                }
                break 'scan;
            }

            // --- Numbers ---
            if ch.is_ascii_digit()
                || (ch == '.' && idx + 1 < n && chars[idx + 1].1.is_ascii_digit())
                || (ch == '-' && idx + 1 < n && chars[idx + 1].1.is_ascii_digit())
            {
                let start = i;
                let mut j = idx + 1;
                while j < n {
                    let c = chars[j].1;
                    if c.is_ascii_digit()
                        || c == '.'
                        || c == 'x'
                        || c == 'X'
                        || matches!(c, 'a'..='f' | 'A'..='F')
                    {
                        j += 1;
                    } else {
                        break;
                    }
                }
                let end = byte_end_of(&chars, j, bytes_len);
                push(&mut spans, start, end, TokenKind::Number);
                idx = j;
                break 'scan;
            }

            // --- Identifiers / keywords / types / functions / namespaces ---
            if is_ident_start(ch) || ch == '$' || ch == '@' || ch == '#' {
                let start = i;
                let mut j = idx + 1;
                while j < n && (is_ident_cont(chars[j].1) || chars[j].1 == '$' || chars[j].1 == '_')
                {
                    j += 1;
                }
                let end = byte_end_of(&chars, j, bytes_len);
                let word = &line[start..end];

                // Attribute/decorator: @foo or #foo
                if word.starts_with('@') || word.starts_with('#') {
                    push(&mut spans, start, end, TokenKind::Macro);
                    idx = j;
                    break 'scan;
                }

                // Namespace qualifier: ident::ident (e.g. `std::cout`)
                // First ident → Type/Property, `::` → Operator, next ident → Property.
                if j + 1 < n && chars[j].1 == ':' && chars[j + 1].1 == ':' {
                    let first_kind = if spec.types.contains(&word) {
                        TokenKind::Type
                    } else {
                        TokenKind::Property
                    };
                    push(&mut spans, start, end, first_kind);
                    // Emit `::` as Operator.
                    push(
                        &mut spans,
                        chars[j].0,
                        byte_end_of(&chars, j + 2, bytes_len),
                        TokenKind::Operator,
                    );
                    idx = j + 2;
                    // Scan the next identifier as Property (if any).
                    if idx < n
                        && (is_ident_cont(chars[idx].1)
                            || chars[idx].1 == '$'
                            || chars[idx].1 == '_')
                    {
                        while idx < n
                            && (is_ident_cont(chars[idx].1)
                                || chars[idx].1 == '$'
                                || chars[idx].1 == '_')
                        {
                            idx += 1;
                        }
                        let prop_end = byte_end_of(&chars, idx, bytes_len);
                        push(&mut spans, chars[j + 2].0, prop_end, TokenKind::Property);
                    }
                    break 'scan;
                }

                // Function call: ident(
                if j < n && chars[j].1 == '(' {
                    if is_kw(word, spec) {
                        push(&mut spans, start, end, TokenKind::Keyword);
                    } else if spec.types.contains(&word) {
                        push(&mut spans, start, end, TokenKind::Type);
                    } else {
                        push(&mut spans, start, end, TokenKind::Function);
                    }
                    idx = j;
                    break 'scan;
                }

                // Keyword / type / plain — types take priority so primitive
                // types (which are also keywords, e.g. `int`, `char`) highlight
                // as Type rather than Keyword.
                if spec.types.contains(&word) {
                    push(&mut spans, start, end, TokenKind::Type);
                } else if is_kw(word, spec) {
                    push(&mut spans, start, end, TokenKind::Keyword);
                } else if word
                    .chars()
                    .next()
                    .map(|c| c.is_uppercase())
                    .unwrap_or(false)
                {
                    push(&mut spans, start, end, TokenKind::Constant);
                } else {
                    push(&mut spans, start, end, TokenKind::Plain);
                }
                idx = j;
                break 'scan;
            }

            // --- Multi-char operators / punctuation ---
            if let Some(op_chars) = operator_len(&chars, idx) {
                let op_byte_end =
                    chars[idx + op_chars - 1].0 + chars[idx + op_chars - 1].1.len_utf8();
                push(&mut spans, i, op_byte_end, TokenKind::Operator);
                idx += op_chars;
                break 'scan;
            }

            // --- Single-char punctuation ---
            push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
            idx += 1;
        }
        // Hard termination guard: idx must strictly advance every iteration,
        // making an infinite loop mathematically impossible on any input.
        if idx <= prev_idx {
            idx = prev_idx + 1;
        }
    }

    spans
}

/// Tokenize a single line for a `Language` using its `LangSpec`.
/// Returns `None` if the language has no spec (handled by dedicated tokenizers).
pub fn highlight_generic(line: &str, lang: Language) -> Option<Vec<HighlightSpan>> {
    let spec = lang_spec(lang)?;
    Some(highlight_with_spec(line, spec))
}
