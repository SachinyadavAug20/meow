//! YAML/Env tokenizer.
//! Highlights comments, keys, booleans, null, numbers, and strings into
//! `HighlightSpan`s using the existing `TokenKind` variants.

use super::{HighlightSpan, TokenKind, is_ident_cont, is_ident_start, push};

/// Tokenize a single line of YAML.
pub fn highlight_yaml(line: &str) -> Vec<HighlightSpan> {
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

    let mut idx = 0;
    while idx < n {
        let prev_idx = idx;
        let (i, ch) = chars[idx];
        'scan: {
            // --- Comments ---
            if ch == '#' {
                push(&mut spans, i, bytes_len, TokenKind::Comment);
                idx = n;
                break 'scan;
            }

            // --- Key: value (key at start of line, before colon-space) ---
            if idx == 0 && is_ident_start(ch) {
                let mut j = idx + 1;
                while j < n && is_ident_cont(chars[j].1) {
                    j += 1;
                }
                let end = byte_end_of(&chars, j, bytes_len);
                // Check if followed by ": "
                if end < bytes_len && line.as_bytes()[end] == b':' {
                    push(&mut spans, i, end, TokenKind::Property);
                    idx = j;
                    break 'scan;
                }
            }

            // --- Booleans ---
            if line[i..].starts_with("true") || line[i..].starts_with("false") {
                let end = if line[i..].starts_with("true") {
                    i + 4
                } else {
                    i + 5
                };
                let next = line[end..].chars().next();
                if next.map(|c| !is_ident_cont(c)).unwrap_or(true) {
                    push(&mut spans, i, end, TokenKind::Constant);
                    idx = end;
                    break 'scan;
                }
            }

            // --- Null ---
            if line[i..].starts_with("null") || line[i..].starts_with("~") {
                let end = if line[i..].starts_with("null") {
                    i + 4
                } else {
                    i + 1
                };
                push(&mut spans, i, end, TokenKind::Constant);
                idx = end;
                break 'scan;
            }

            // --- Numbers ---
            if ch.is_ascii_digit()
                || (ch == '-' && idx + 1 < n && chars[idx + 1].1.is_ascii_digit())
            {
                let start = i;
                let mut j = idx + 1;
                while j < n && chars[j].1.is_ascii_digit() {
                    j += 1;
                }
                let end = byte_end_of(&chars, j, bytes_len);
                push(&mut spans, start, end, TokenKind::Number);
                idx = j;
                break 'scan;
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
                    let end = byte_end_of(&chars, j + 1, bytes_len);
                    push(&mut spans, i, end, TokenKind::String);
                    idx = j + 1;
                } else {
                    push(&mut spans, i, bytes_len, TokenKind::String);
                    idx = n;
                }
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

/// Tokenize a single line of Env file.
pub fn highlight_env(line: &str) -> Vec<HighlightSpan> {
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

    let mut idx = 0;
    while idx < n {
        let prev_idx = idx;
        let (i, ch) = chars[idx];
        'scan: {
            // --- Comments ---
            if ch == '#' {
                push(&mut spans, i, bytes_len, TokenKind::Comment);
                idx = n;
                break 'scan;
            }

            // --- KEY=VALUE ---
            if idx == 0 && is_ident_start(ch) {
                let mut j = idx + 1;
                while j < n && is_ident_cont(chars[j].1) {
                    j += 1;
                }
                let end = byte_end_of(&chars, j, bytes_len);
                // Check for = or :=
                if end < bytes_len && line.as_bytes()[end] == b'=' {
                    push(&mut spans, i, end, TokenKind::Property);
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
                    let end = byte_end_of(&chars, j + 1, bytes_len);
                    push(&mut spans, i, end, TokenKind::String);
                    idx = j + 1;
                } else {
                    push(&mut spans, i, bytes_len, TokenKind::String);
                    idx = n;
                }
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
