use meow_core::{Language, NativeHighlighter, SyntaxHighlighter, TokenKind};

pub struct Highlighter {
    inner: NativeHighlighter,
}

impl Default for Highlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl Highlighter {
    pub fn new() -> Self {
        Self {
            inner: NativeHighlighter::new(),
        }
    }

    pub fn highlight_line(&self, lang: Language, line: &str) -> Vec<meow_core::HighlightSpan> {
        self.inner.highlight_line(lang, line)
    }

    /// Returns the color associated with a token kind (Tokyo Night palette).
    pub fn color_for(kind: TokenKind) -> u32 {
        match kind {
            TokenKind::Plain => 0xc0caf5,
            TokenKind::Keyword => 0xbb9af7,
            TokenKind::Type => 0x2ac3de,
            TokenKind::Function => 0x7aa2f7,
            TokenKind::String => 0x9ece6a,
            TokenKind::Number => 0xff9e64,
            TokenKind::Comment => 0x565f89,
            TokenKind::Operator => 0x89ddff,
            TokenKind::Punctuation => 0x89ddff,
            TokenKind::Property => 0x73daca,
            TokenKind::Macro => 0xf7768e,
            TokenKind::Constant => 0xff9e64,
            TokenKind::Heading => 0x7dcfff,
            TokenKind::Section => 0x7dcfff,
        }
    }
}
