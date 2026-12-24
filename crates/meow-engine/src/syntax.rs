use meow_core::{Language, NativeHighlighter, SyntaxHighlighter};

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
}
