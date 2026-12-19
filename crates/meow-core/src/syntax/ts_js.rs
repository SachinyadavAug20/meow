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
        "function",
        "const",
        "let",
        "var",
        "if",
        "else",
        "return",
        "class",
        "interface",
        "type",
        "import",
        "export",
        "from",
        "as",
        "async",
        "await",
        "new",
        "this",
        "super",
        "true",
        "false",
        "null",
        "undefined",
        "typeof",
        "instanceof",
        "in",
        "of",
    ];

    let mut idx = 0;
    while idx < n {
        let (i, ch) = chars[idx];

        if ch == '`' {
            let mut j = idx + 1;
            while j < n {
                if chars[j].1 == '\\' {
                    j += 2;
                    continue;
                }
                if chars[j].1 == '`' {
                    break;
                }
                if j + 1 < n && chars[j].1 == '$' && chars[j + 1].1 == '{' {
                    push(&mut spans, i, j, TokenKind::String);
                    push(
                        &mut spans,
                        chars[j].0,
                        chars[j].0 + 2,
                        TokenKind::Punctuation,
                    );
                    j += 2;
                    continue;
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

        if ch.is_ascii_digit() || (ch == '.' && idx + 1 < n && chars[idx + 1].1.is_ascii_digit()) {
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
                TokenKind::Type
            } else if j < n && chars[j].1 == '(' {
                TokenKind::Function
            } else {
                TokenKind::Plain
            };
            push(&mut spans, start, end, kind);
            idx = j;
            continue;
        }

        if ch == '.' && idx + 1 < n && is_ident_start(chars[idx + 1].1) {
            push(&mut spans, i, i + 1, TokenKind::Punctuation);
            idx += 1;
            let start = chars[idx].0;
            let mut j = idx + 1;
            while j < n && is_ident_cont(chars[j].1) {
                j += 1;
            }
            let end = byte_end_of(&chars, j, bytes_len);
            push(&mut spans, start, end, TokenKind::Property);
            idx = j;
            continue;
        }

        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        idx += 1;
    }

    spans
}
