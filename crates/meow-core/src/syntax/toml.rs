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

    let mut idx = 0;
    let mut in_string = false;
    let mut string_start = 0;

    while idx < n {
        let (i, ch) = chars[idx];

        if in_string {
            if ch == '\\' {
                idx += 2;
                continue;
            }
            if ch == '"' {
                push(&mut spans, string_start, i + 1, TokenKind::String);
                in_string = false;
            }
            idx += 1;
            continue;
        }

        if ch == '#' {
            push(&mut spans, i, bytes_len, TokenKind::Comment);
            break;
        }

        if ch == '"' {
            in_string = true;
            string_start = i;
            idx += 1;
            continue;
        }

        if ch == '[' || ch == ']' {
            push(&mut spans, i, i + 1, TokenKind::Section);
            idx += 1;
            continue;
        }

        if ch == '=' {
            push(&mut spans, i, i + 1, TokenKind::Operator);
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

        if is_ident_start(ch) || ch == '-' {
            let start = i;
            let mut j = idx + 1;
            while j < n {
                let c = chars[j].1;
                if is_ident_cont(c) || c == '-' {
                    j += 1;
                } else {
                    break;
                }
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
