use super::{HighlightSpan, TokenKind, is_ident_cont, is_ident_start, push};

pub fn highlight(line: &str) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    let mut in_string = false;
    let mut in_char = false;
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut string_start = 0;

    while i < bytes.len() {
        let ch = bytes[i] as char;

        if in_line_comment {
            if ch == '\n' {
                in_line_comment = false;
            } else {
                i += ch.len_utf8();
                continue;
            }
        }
        if in_block_comment {
            if i + 1 < bytes.len() && ch == '*' && bytes[i + 1] as char == '/' {
                in_block_comment = false;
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
            if ch == '"' {
                push(&mut spans, string_start, i + 1, TokenKind::String);
                in_string = false;
            }
            i += ch.len_utf8();
            continue;
        }
        if in_char {
            if ch == '\\' {
                i += 2;
                continue;
            }
            if ch == '\'' {
                push(&mut spans, string_start, i + 1, TokenKind::String);
                in_char = false;
            }
            i += ch.len_utf8();
            continue;
        }

        if i + 1 < bytes.len() && ch == '/' && bytes[i + 1] as char == '/' {
            push(&mut spans, i, bytes.len(), TokenKind::Comment);
            break;
        }
        if i + 1 < bytes.len() && ch == '/' && bytes[i + 1] as char == '*' {
            in_block_comment = true;
            i += 2;
            continue;
        }
        if ch == '"' {
            in_string = true;
            string_start = i;
            i += 1;
            continue;
        }
        if ch == '\'' {
            in_char = true;
            string_start = i;
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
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
            if RUST_KEYWORDS.contains(&word) {
                push(&mut spans, start, i, TokenKind::Keyword);
            } else if RUST_TYPES.contains(&word) {
                push(&mut spans, start, i, TokenKind::Type);
            } else if RUST_MACROS.contains(&word) {
                push(&mut spans, start, i, TokenKind::Macro);
            } else if word
                .chars()
                .next()
                .map(|c| c.is_uppercase())
                .unwrap_or(false)
            {
                push(&mut spans, start, i, TokenKind::Constant);
            } else {
                push(&mut spans, start, i, TokenKind::Plain);
            }
            continue;
        }
        if ch == '!' {
            push(&mut spans, i, i + 1, TokenKind::Macro);
            i += 1;
            continue;
        }
        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        i += ch.len_utf8();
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
