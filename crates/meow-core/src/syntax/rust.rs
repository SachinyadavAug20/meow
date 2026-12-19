use super::{HighlightSpan, TokenKind, is_ident_cont, is_ident_start, push};

pub fn highlight(line: &str) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    // Collect (byte_index, char) pairs. Every byte_index is a valid char
    // boundary, so any span built from them is safe to slice.
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let n = chars.len();
    let bytes_len = line.len();

    // byte_end_of(j) returns the exclusive byte end of the consumed range
    // [start_idx..j), which is the byte start of char j (or bytes_len if j is
    // past the last char).
    fn byte_end_of(chars: &[(usize, char)], j: usize, bytes_len: usize) -> usize {
        if j >= chars.len() {
            bytes_len
        } else {
            chars[j].0
        }
    }

    let mut idx = 0;
    while idx < n {
        let (i, ch) = chars[idx];

        if ch == '/' && idx + 1 < n {
            let next_ch = chars[idx + 1].1;
            if next_ch == '/' {
                push(&mut spans, i, bytes_len, TokenKind::Comment);
                break;
            }
            if next_ch == '*' {
                // Block comment: scan to closing `*/`.
                let mut j = idx + 2;
                while j + 1 < n {
                    if chars[j].1 == '*' && chars[j + 1].1 == '/' {
                        break;
                    }
                    j += 1;
                }
                if j + 1 < n {
                    // Closing `*/` found: include it and advance past it.
                    let end = byte_end_of(&chars, j + 2, bytes_len);
                    push(&mut spans, i, end, TokenKind::Comment);
                    idx = j + 2;
                } else {
                    // Unterminated block comment to end of line.
                    push(&mut spans, i, bytes_len, TokenKind::Comment);
                    idx = n;
                }
                continue;
            }
        }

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
                let end = byte_end_of(&chars, j + 1, bytes_len);
                push(&mut spans, i, end, TokenKind::String);
                idx = j + 1;
            } else {
                push(&mut spans, i, bytes_len, TokenKind::String);
                idx = n;
            }
            continue;
        }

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
            continue;
        }

        if ch.is_ascii_digit() {
            let start = i;
            let mut j = idx + 1;
            while j < n && chars[j].1.is_ascii_digit() {
                j += 1;
            }
            let end = byte_end_of(&chars, j, bytes_len);
            push(&mut spans, start, end, TokenKind::Number);
            idx = j;
            continue;
        }

        if is_ident_start(ch) {
            let start = i;
            let mut j = idx + 1;
            while j < n && is_ident_cont(chars[j].1) {
                j += 1;
            }
            let end = byte_end_of(&chars, j, bytes_len);
            let word = &line[start..end];
            let kind = if RUST_KEYWORDS.contains(&word) {
                TokenKind::Keyword
            } else if RUST_TYPES.contains(&word) {
                TokenKind::Type
            } else if RUST_MACROS.contains(&word) {
                TokenKind::Macro
            } else if word
                .chars()
                .next()
                .map(|c| c.is_uppercase())
                .unwrap_or(false)
            {
                TokenKind::Constant
            } else {
                TokenKind::Plain
            };
            push(&mut spans, start, end, kind);
            idx = j;
            continue;
        }

        if ch == '!' {
            push(&mut spans, i, i + 1, TokenKind::Macro);
        } else {
            push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        }
        idx += 1;
    }

    spans
}

const RUST_KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn",
];

const RUST_TYPES: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32",
    "f64", "bool", "char", "str", "Vec", "String", "Option", "Result", "Some", "None", "Ok", "Err",
];

const RUST_MACROS: &[&str] = &[
    "print!",
    "println!",
    "format!",
    "eprint!",
    "eprintln!",
    "todo!",
    "unimplemented!",
];
