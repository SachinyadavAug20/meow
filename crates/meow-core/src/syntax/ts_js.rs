use super::{HighlightSpan, TokenKind, is_ident_cont, is_ident_start, push};

pub fn highlight(line: &str) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    let mut in_string = false;
    let mut in_template = false;
    let mut string_start = 0;
    let mut quote_char = '"';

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

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_template {
            if ch == '`' {
                push(&mut spans, string_start, i + 1, TokenKind::String);
                in_template = false;
            } else if i + 1 < bytes.len() && ch == '$' && bytes[i + 1] as char == '{' {
                push(&mut spans, string_start, i, TokenKind::String);
                push(&mut spans, i, i + 2, TokenKind::Punctuation);
                i += 2;
                continue;
            }
            i += ch.len_utf8();
            continue;
        }
        if in_string {
            if ch == '\\' {
                i += 2;
                continue;
            }
            if ch == quote_char {
                push(&mut spans, string_start, i + 1, TokenKind::String);
                in_string = false;
            }
            i += ch.len_utf8();
            continue;
        }
        if ch == '/' && i + 1 < bytes.len() && bytes[i + 1] as char == '/' {
            push(&mut spans, i, bytes.len(), TokenKind::Comment);
            break;
        }
        if ch == '`' {
            in_template = true;
            string_start = i;
            i += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            in_string = true;
            string_start = i;
            quote_char = ch;
            i += 1;
            continue;
        }
        if ch.is_ascii_digit()
            || (ch == '.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit())
        {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                i += 1;
            }
            push(&mut spans, start, i, TokenKind::Number);
            continue;
        }
        if is_ident_start(ch) {
            let start = i;
            while i < bytes.len() && is_ident_cont(bytes[i] as char) {
                i += 1;
            }
            let word = &line[start..i];
            if KEYWORDS.contains(&word) {
                push(&mut spans, start, i, TokenKind::Keyword);
            } else if word
                .chars()
                .next()
                .map(|c| c.is_uppercase())
                .unwrap_or(false)
            {
                push(&mut spans, start, i, TokenKind::Type);
            } else if i < bytes.len() && bytes[i] as char == '(' {
                push(&mut spans, start, i, TokenKind::Function);
            } else {
                push(&mut spans, start, i, TokenKind::Plain);
            }
            continue;
        }
        if ch == '.' && i + 1 < bytes.len() && is_ident_start(bytes[i + 1] as char) {
            push(&mut spans, i, i + 1, TokenKind::Punctuation);
            i += 1;
            let start = i;
            while i < bytes.len() && is_ident_cont(bytes[i] as char) {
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
