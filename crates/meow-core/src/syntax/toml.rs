use super::{HighlightSpan, TokenKind, is_ident_cont, is_ident_start, push};

pub fn highlight(line: &str) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    let mut in_string = false;
    let mut string_start = 0;

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_string {
            if ch == '\\' {
                i += 2;
                continue;
            }
            if ch == '"' {
                push(&mut spans, string_start, i + 1, TokenKind::String);
                in_string = false;
            }
            i += ch.len_utf8();
            continue;
        }
        if ch == '#' {
            push(&mut spans, i, bytes.len(), TokenKind::Comment);
            break;
        }
        if ch == '"' {
            in_string = true;
            string_start = i;
            i += 1;
            continue;
        }
        if ch == '[' || ch == ']' {
            push(&mut spans, i, i + 1, TokenKind::Section);
            i += 1;
            continue;
        }
        if ch == '=' {
            push(&mut spans, i, i + 1, TokenKind::Operator);
            i += 1;
            continue;
        }
        if ch.is_ascii_digit()
            || (ch == '-' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit())
        {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                i += 1;
            }
            push(&mut spans, start, i, TokenKind::Number);
            continue;
        }
        if is_ident_start(ch) || ch == '-' {
            let start = i;
            while i < bytes.len() && (is_ident_cont(bytes[i] as char) || bytes[i] as char == '-') {
                i += 1;
            }
            push(&mut spans, start, i, TokenKind::Property);
            continue;
        }
        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        i += ch.len_utf8();
    }
    spans
}
