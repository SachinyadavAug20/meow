use super::{HighlightSpan, TokenKind, is_ident_cont, push};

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

    let mut idx = 0;
    while idx < n {
        let (i, ch) = chars[idx];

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

        if ch == ':' || ch == ',' || ch == '{' || ch == '}' || ch == '[' || ch == ']' {
            push(&mut spans, i, i + 1, TokenKind::Punctuation);
            idx += 1;
            continue;
        }

        if ch.is_ascii_digit() || (ch == '-' && idx + 1 < n && chars[idx + 1].1.is_ascii_digit()) {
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

        if ch == 't' || ch == 'f' || ch == 'n' {
            let start = i;
            let mut j = idx + 1;
            while j < n && is_ident_cont(chars[j].1) {
                j += 1;
            }
            let end = byte_end_of(&chars, j, bytes_len);
            push(&mut spans, start, end, TokenKind::Constant);
            idx = j;
            continue;
        }

        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        idx += 1;
    }

    spans
}
