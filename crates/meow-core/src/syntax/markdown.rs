use super::{HighlightSpan, TokenKind, push};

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
    let mut in_code = false;
    let mut code_start = 0;

    while idx < n {
        let (i, ch) = chars[idx];

        if in_code {
            if ch == '`' {
                push(&mut spans, code_start, i + 1, TokenKind::String);
                in_code = false;
            }
            idx += 1;
            continue;
        }

        if ch == '`' {
            in_code = true;
            code_start = i;
            idx += 1;
            continue;
        }

        if idx == 0 && ch == '#' {
            let mut j = idx;
            while j < n && chars[j].1 == '#' {
                j += 1;
            }
            let end = byte_end_of(&chars, j, bytes_len);
            push(&mut spans, i, end, TokenKind::Heading);
            idx = j;
            continue;
        }

        if idx == 0 && (ch == '-' || ch == '*' || ch == '+') {
            push(&mut spans, i, i + 1, TokenKind::Punctuation);
            idx += 1;
            continue;
        }

        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Plain);
        idx += 1;
    }

    spans
}
