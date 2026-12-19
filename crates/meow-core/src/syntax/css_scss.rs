//! CSS/SCSS tokenizer.
//! Highlights comments, selectors, @rules, properties, values, hex colors, and
//! strings into `HighlightSpan`s using the existing `TokenKind` variants.

use super::{HighlightSpan, TokenKind, is_ident_cont, is_ident_start, push};

/// Tokenize a single line of CSS/SCSS.
pub fn highlight_css(line: &str) -> Vec<HighlightSpan> {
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

    const AT_RULES: &[&str] = &[
        "media",
        "supports",
        "import",
        "charset",
        "namespace",
        "keyframes",
        "font-face",
        "page",
        "viewport",
        "counter-style",
        "font-feature-values",
        "property",
    ];

    let mut idx = 0;
    while idx < n {
        let prev_idx = idx;
        let (i, ch) = chars[idx];
        'scan: {
            // --- Comments: /* ... */ ---
            if line[i..].starts_with("/*") {
                let mut j = idx + 2;
                while j + 1 < n {
                    if chars[j].1 == '*' && chars[j + 1].1 == '/' {
                        push(&mut spans, i, chars[j].0 + 2, TokenKind::Comment);
                        idx = j + 2;
                        break 'scan;
                    }
                    j += 1;
                }
                push(&mut spans, i, bytes_len, TokenKind::Comment);
                idx = n;
                break 'scan;
            }

            // --- Comments: // ... ---
            if line[i..].starts_with("//") {
                push(&mut spans, i, bytes_len, TokenKind::Comment);
                idx = n;
                break 'scan;
            }

            // --- At-rules: @media, @import, etc. ---
            if ch == '@' {
                let mut j = idx + 1;
                while j < n && is_ident_cont(chars[j].1) {
                    j += 1;
                }
                let end = byte_end_of(&chars, j, bytes_len);
                let word = &line[i + 1..end];
                let kind = if AT_RULES.contains(&word) {
                    TokenKind::Keyword
                } else {
                    TokenKind::Function
                };
                push(&mut spans, i, end, kind);
                idx = j;
                break 'scan;
            }

            // --- Hex colors: #abc #abcdef ---
            if ch == '#' {
                let mut j = idx + 1;
                while j < n {
                    let c = chars[j].1;
                    if c.is_ascii_digit() || c.is_ascii_hexdigit() {
                        j += 1;
                    } else {
                        break;
                    }
                }
                if j - idx >= 3 {
                    push(&mut spans, i, chars[j].0, TokenKind::Constant);
                    idx = j;
                    break 'scan;
                }
            }

            // --- Strings ---
            if ch == '"' || ch == '\'' {
                let quote = ch;
                let mut j = idx + 1;
                while j < n {
                    if chars[j].1 == '\\' {
                        j += 2;
                        continue;
                    }
                    if chars[j].1 == quote {
                        break;
                    }
                    j += 1;
                }
                if j < n && chars[j].1 == quote {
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

            // --- Numbers and units ---
            if ch.is_ascii_digit()
                || (ch == '.' && idx + 1 < n && chars[idx + 1].1.is_ascii_digit())
            {
                let start = i;
                let mut j = idx + 1;
                while j < n {
                    let c = chars[j].1;
                    if c.is_ascii_digit() || c == '.' {
                        j += 1;
                    } else {
                        break;
                    }
                }
                // Units
                while j < n {
                    let c = chars[j].1;
                    if is_ident_start(c) {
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

            // --- Identifiers: selectors, properties ---
            if is_ident_start(ch) || ch == '.' || ch == '#' || ch == '*' || ch == '&' || ch == ':' {
                let start = i;
                let mut j = idx + 1;
                while j < n {
                    let c = chars[j].1;
                    if is_ident_cont(c) || c == '-' || c == '.' || c == '#' || c == ':' || c == '*'
                    {
                        j += 1;
                    } else {
                        break;
                    }
                }
                let end = byte_end_of(&chars, j, bytes_len);
                let word = &line[start..end];
                let kind = if word.starts_with('.') || word.starts_with('#') {
                    TokenKind::Type
                } else if word == "&" {
                    TokenKind::Operator
                } else if word.starts_with(':') {
                    TokenKind::Punctuation
                } else if j < n && chars[j].1 == ':' {
                    TokenKind::Property
                } else {
                    TokenKind::Plain
                };
                push(&mut spans, start, end, kind);
                idx = j;
                break 'scan;
            }

            push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
            idx += 1;
        }
        // Hard termination guard: idx must strictly advance every iteration.
        if idx <= prev_idx {
            idx = prev_idx + 1;
        }
    }

    spans
}
