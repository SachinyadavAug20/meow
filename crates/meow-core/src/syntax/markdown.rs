use super::{HighlightSpan, TokenKind, push};

pub fn highlight(line: &str) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    let mut in_code = false;
    let mut code_start = 0;

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_code {
            if ch == '`' {
                push(&mut spans, code_start, i + 1, TokenKind::String);
                in_code = false;
            }
            i += ch.len_utf8();
            continue;
        }
        if ch == '`' {
            in_code = true;
            code_start = i;
            i += 1;
            continue;
        }
        if i == 0 && ch == '#' {
            let start = i;
            while i < bytes.len() && bytes[i] as char == '#' {
                i += 1;
            }
            push(&mut spans, start, i, TokenKind::Heading);
            continue;
        }
        if i == 0 && (ch == '-' || ch == '*' || ch == '+') {
            push(&mut spans, i, i + 1, TokenKind::Punctuation);
            i += ch.len_utf8();
            continue;
        }
        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Plain);
        i += ch.len_utf8();
    }
    spans
}
