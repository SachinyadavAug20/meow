//! Data-driven generic code tokenizer for C-family, scripting, and systems
//! languages. Uses `LangSpec` from `lang_specs.rs` to drive deterministic,
//! zero-dependency scanning of comments, strings, numbers, keywords, types,
//! identifiers, function calls, attributes/decorators, and operators into
//! `HighlightSpan`s using the existing `TokenKind` variants.

use super::{HighlightSpan, LangSpec, TokenKind, is_ident_cont, is_ident_start, push};
use crate::Language;
use crate::syntax::lang_specs::lang_spec;

/// Tokenize a single line using a `LangSpec`.
pub fn highlight_with_spec(line: &str, spec: LangSpec) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let n = chars.len();
    let bytes_len = line.len();

    fn byte_end_of(chars: &[(usize, char)], j: usize, bytes_len: usize) -> usize {
        if j >= chars.len() {
            bytes_len
        } else {
            chars[j].0
        }
    }

    fn is_kw(word: &str, spec: LangSpec) -> bool {
        if spec.case_insensitive_keywords {
            spec.keywords.iter().any(|kw| kw.eq_ignore_ascii_case(word))
        } else {
            spec.keywords.contains(&word)
        }
    }

    let mut idx = 0;
    while idx < n {
        let prev_idx = idx;
        let (i, ch) = chars[idx];
        'scan: {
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

            // --- Identifiers / keywords / types / functions / attributes ---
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

                // Keyword / type / plain
                if is_kw(word, spec) {
                    push(&mut spans, start, end, TokenKind::Keyword);
                } else if spec.types.contains(&word) {
                    push(&mut spans, start, end, TokenKind::Type);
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

            // --- Operators / punctuation ---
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
