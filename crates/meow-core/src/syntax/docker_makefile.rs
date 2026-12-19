//! Dockerfile/Makefile tokenizer.
//! Highlights comments, instructions, targets, variables, and strings into
//! `HighlightSpan`s using the existing `TokenKind` variants.

use super::{HighlightSpan, TokenKind, is_ident_cont, is_ident_start, push};

/// Tokenize a single line of Dockerfile.
pub fn highlight_dockerfile(line: &str) -> Vec<HighlightSpan> {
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

    const INSTRUCTIONS: &[&str] = &[
        "FROM",
        "RUN",
        "CMD",
        "LABEL",
        "MAINTAINER",
        "EXPOSE",
        "ENV",
        "ADD",
        "COPY",
        "ENTRYPOINT",
        "VOLUME",
        "USER",
        "WORKDIR",
        "ARG",
        "ONBUILD",
        "STOPSIGNAL",
        "HEALTHCHECK",
        "SHELL",
    ];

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

            // --- Instruction at start of line ---
            if idx == 0 && is_ident_start(ch) {
                let mut j = idx + 1;
                while j < n && is_ident_cont(chars[j].1) {
                    j += 1;
                }
                let end = byte_end_of(&chars, j, bytes_len);
                let word = &line[i..end];
                if INSTRUCTIONS.contains(&word) {
                    push(&mut spans, i, end, TokenKind::Keyword);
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

/// Tokenize a single line of Makefile.
pub fn highlight_makefile(line: &str) -> Vec<HighlightSpan> {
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

    const RECIPES: &[&str] = &[
        "all", "clean", "install", "build", "test", "run", "help", "default",
    ];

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

            // --- Target: target: prerequisites ---
            if idx == 0 && is_ident_start(ch) {
                let mut j = idx + 1;
                while j < n && is_ident_cont(chars[j].1) {
                    j += 1;
                }
                let end = byte_end_of(&chars, j, bytes_len);
                // Check for :
                if end < bytes_len && line.as_bytes()[end] == b':' {
                    let word = &line[i..end];
                    let kind = if RECIPES.contains(&word) {
                        TokenKind::Keyword
                    } else {
                        TokenKind::Function
                    };
                    push(&mut spans, i, end, kind);
                    push(&mut spans, end, end + 1, TokenKind::Punctuation);
                    idx = j;
                    break 'scan;
                }
            }

            // --- Variable: $(VAR) or ${VAR} ---
            if ch == '$' && idx + 1 < n && (chars[idx + 1].1 == '(' || chars[idx + 1].1 == '{') {
                let end_delim = if chars[idx + 1].1 == '(' { ')' } else { '}' };
                let mut j = idx + 2;
                while j < n && chars[j].1 != end_delim {
                    j += 1;
                }
                if j < n {
                    push(&mut spans, i, chars[j].0 + 1, TokenKind::Constant);
                    idx = j + 1;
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
