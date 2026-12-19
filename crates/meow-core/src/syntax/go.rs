use super::{HighlightSpan, TokenKind, is_ident_cont, is_ident_start, push};

pub fn highlight(line: &str) -> Vec<HighlightSpan> {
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

    const KEYWORDS: &[&str] = &[
        "func",
        "var",
        "const",
        "type",
        "if",
        "else",
        "for",
        "range",
        "return",
        "go",
        "select",
        "interface",
        "struct",
        "map",
        "chan",
        "defer",
        "break",
        "continue",
        "goto",
        "fallthrough",
        "true",
        "false",
        "nil",
        "package",
        "import",
    ];

    let mut idx = 0;
    while idx < n {
        let (i, ch) = chars[idx];

        if ch == '`' {
            let mut j = idx + 1;
            while j < n && chars[j].1 != '`' {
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

        if ch == '/' && idx + 1 < n && chars[idx + 1].1 == '/' {
            push(&mut spans, i, bytes_len, TokenKind::Comment);
            break;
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
            let kind = if KEYWORDS.contains(&word) {
                TokenKind::Keyword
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

        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        idx += 1;
    }

    spans
}
