use meow_core::syntax::NativeHighlighter;
use meow_core::{Language, SyntaxHighlighter};

const UNICODE_LINE: &str = "foo — bar → baz ▸ 🦀 日本語";

#[test]
fn rust_highlight_multibyte_line_does_not_panic() {
    let h = NativeHighlighter::new();
    // A Rust line containing multi-byte Unicode must not cause a slicing panic.
    let line = "let x = \"🦀 — 日本\"; // comment";
    let spans = h.highlight_line(Language::Rust, line);
    // All span byte offsets must be valid char boundaries.
    for span in &spans {
        assert!(
            line.is_char_boundary(span.start_byte),
            "start_byte {} is not a char boundary",
            span.start_byte
        );
        assert!(
            line.is_char_boundary(span.end_byte),
            "end_byte {} is not a char boundary",
            span.end_byte
        );
        // Slicing must not panic:
        let _ = &line[span.start_byte..span.end_byte];
    }
}

#[test]
fn all_highlighters_safe_on_multibyte_line() {
    let h = NativeHighlighter::new();
    let langs = [
        Language::Rust,
        Language::Toml,
        Language::TypeScript,
        Language::JavaScript,
        Language::Python,
        Language::Go,
        Language::Json,
        Language::Markdown,
    ];
    for lang in langs {
        let spans = h.highlight_line(lang, UNICODE_LINE);
        let mut last_end = 0;
        for span in &spans {
            assert!(
                span.start_byte >= last_end,
                "spans must not overlap or go backwards"
            );
            assert!(
                UNICODE_LINE.is_char_boundary(span.start_byte),
                "start_byte {} not a char boundary for {:?}",
                span.start_byte,
                lang
            );
            assert!(
                UNICODE_LINE.is_char_boundary(span.end_byte),
                "end_byte {} not a char boundary for {:?}",
                span.end_byte,
                lang
            );
            // Slicing must not panic:
            let _ = &UNICODE_LINE[span.start_byte..span.end_byte];
            last_end = span.end_byte;
        }
        // Span bytes must sum sensibly (no gaps past line end).
        assert!(last_end <= UNICODE_LINE.len());
    }
}

#[test]
fn plain_text_highlighter_returns_no_spans() {
    let h = NativeHighlighter::new();
    let spans = h.highlight_line(Language::PlainText, UNICODE_LINE);
    assert!(spans.is_empty());
}
