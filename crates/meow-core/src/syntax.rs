use crate::Language;

/// A single syntax highlight token kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TokenKind {
    #[default]
    Plain,
    Keyword,
    Type,
    Function,
    String,
    Number,
    Comment,
    Operator,
    Punctuation,
    Property,
    Macro,
    Constant,
    Heading,
    Section,
}

/// A highlighted span within a line of text.
///
/// `start_byte` and `end_byte` are byte offsets into the line string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub kind: TokenKind,
}

impl HighlightSpan {
    pub fn new(start_byte: usize, end_byte: usize, kind: TokenKind) -> Self {
        Self {
            start_byte,
            end_byte,
            kind,
        }
    }
}

/// Trait for syntax highlighting a single line of text.
pub trait SyntaxHighlighter: Send + Sync {
    /// Returns the list of highlight spans for `line` (language-specific).
    fn highlight_line(&self, lang: Language, line: &str) -> Vec<HighlightSpan>;
}

/// Fast, native, zero-dependency syntax highlighter.
///
/// Tokenizes Rust, TOML, TypeScript/JavaScript, Python, Go, JSON, and Markdown
/// using simple deterministic scanning. No external tree-sitter or C toolchain
/// required, keeping the binary small and build times fast.
pub struct NativeHighlighter;

impl Default for NativeHighlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeHighlighter {
    pub fn new() -> Self {
        Self
    }
}

impl SyntaxHighlighter for NativeHighlighter {
    fn highlight_line(&self, lang: Language, line: &str) -> Vec<HighlightSpan> {
        match lang {
            Language::Rust => highlight_rust(line),
            Language::Toml => highlight_toml(line),
            Language::TypeScript | Language::JavaScript => highlight_ts_js(line),
            Language::Python => highlight_python(line),
            Language::Go => highlight_go(line),
            Language::Json => highlight_json(line),
            Language::Markdown => highlight_markdown(line),
            Language::PlainText => vec![],
        }
    }
}

// ---------------------------------------------------------------------------
// Language-specific highlighters
// ---------------------------------------------------------------------------

fn push(span: &mut Vec<HighlightSpan>, start: usize, end: usize, kind: TokenKind) {
    if end > start {
        span.push(HighlightSpan::new(start, end, kind));
    }
}

fn is_ident_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

fn is_ident_cont(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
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

fn highlight_rust(line: &str) -> Vec<HighlightSpan> {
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

        // Line comment
        if i + 1 < bytes.len() && ch == '/' && bytes[i + 1] as char == '/' {
            push(&mut spans, i, bytes.len(), TokenKind::Comment);
            break;
        }
        // Block comment
        if i + 1 < bytes.len() && ch == '/' && bytes[i + 1] as char == '*' {
            in_block_comment = true;
            i += 2;
            continue;
        }
        // String literal
        if ch == '"' {
            in_string = true;
            string_start = i;
            i += 1;
            continue;
        }
        // Char literal
        if ch == '\'' {
            in_char = true;
            string_start = i;
            i += 1;
            continue;
        }
        // Number
        if ch.is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                i += 1;
            }
            push(&mut spans, start, i, TokenKind::Number);
            continue;
        }
        // Identifier / keyword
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
        // Macro invocation `foo!`
        if ch == '!' {
            push(&mut spans, i, i + 1, TokenKind::Macro);
            i += 1;
            continue;
        }
        // Punctuation / operator
        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        i += ch.len_utf8();
    }

    spans
}

fn highlight_toml(line: &str) -> Vec<HighlightSpan> {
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

fn highlight_ts_js(line: &str) -> Vec<HighlightSpan> {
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

fn highlight_python(line: &str) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    let mut in_string = false;
    let mut string_start = 0;
    let mut quote_char = '"';

    const KEYWORDS: &[&str] = &[
        "def", "class", "if", "else", "elif", "for", "while", "try", "except", "finally", "with",
        "as", "import", "from", "return", "yield", "async", "await", "lambda", "True", "False",
        "None", "and", "or", "not", "in", "is",
    ];

    while i < bytes.len() {
        let ch = bytes[i] as char;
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
        if ch == '#' {
            push(&mut spans, i, bytes.len(), TokenKind::Comment);
            break;
        }
        if ch == '"' || ch == '\'' {
            in_string = true;
            string_start = i;
            quote_char = ch;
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
            if KEYWORDS.contains(&word) {
                push(&mut spans, start, i, TokenKind::Keyword);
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
        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        i += ch.len_utf8();
    }
    spans
}

fn highlight_go(line: &str) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    let mut in_string = false;
    let mut in_raw_string = false;
    let mut string_start = 0;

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

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_raw_string {
            if ch == '`' {
                push(&mut spans, string_start, i + 1, TokenKind::String);
                in_raw_string = false;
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
        if ch == '/' && i + 1 < bytes.len() && bytes[i + 1] as char == '/' {
            push(&mut spans, i, bytes.len(), TokenKind::Comment);
            break;
        }
        if ch == '`' {
            in_raw_string = true;
            string_start = i;
            i += 1;
            continue;
        }
        if ch == '"' {
            in_string = true;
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
            if KEYWORDS.contains(&word) {
                push(&mut spans, start, i, TokenKind::Keyword);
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
        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        i += ch.len_utf8();
    }
    spans
}

fn highlight_json(line: &str) -> Vec<HighlightSpan> {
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
        if ch == '"' {
            in_string = true;
            string_start = i;
            i += 1;
            continue;
        }
        if ch == ':' {
            push(&mut spans, i, i + 1, TokenKind::Punctuation);
            i += 1;
            continue;
        }
        if ch == ',' || ch == '{' || ch == '}' || ch == '[' || ch == ']' {
            push(&mut spans, i, i + 1, TokenKind::Punctuation);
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
        if ch == 't' || ch == 'f' || ch == 'n' {
            let start = i;
            while i < bytes.len() && is_ident_cont(bytes[i] as char) {
                i += 1;
            }
            push(&mut spans, start, i, TokenKind::Constant);
            continue;
        }
        push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
        i += ch.len_utf8();
    }
    spans
}

fn highlight_markdown(line: &str) -> Vec<HighlightSpan> {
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
        // Heading markers (#, ##, etc.)
        if i == 0 && ch == '#' {
            let start = i;
            while i < bytes.len() && bytes[i] as char == '#' {
                i += 1;
            }
            push(&mut spans, start, i, TokenKind::Heading);
            continue;
        }
        // List markers (-, *, +)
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
