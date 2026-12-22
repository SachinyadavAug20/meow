//! Unit tests for the native Markdown syntax highlighter.

use crate::syntax::{TokenKind, markdown::highlight};

#[test]
fn headings_are_heading_kind() {
    for level in 1..=6 {
        let line = format!("{} {}", "#".repeat(level), "Title");
        let spans = highlight(&line);
        assert!(!spans.is_empty(), "heading level {level} produced no spans");
        // The entire ATX heading line (e.g. `## Title`, not just `##`) is
        // colored `Heading`.
        assert_eq!(spans[0].kind, TokenKind::Heading);
        assert_eq!(spans[0].start_byte, 0);
        assert_eq!(spans[0].end_byte, line.len());
        assert_eq!(spans.len(), 1, "heading line should be a single span");
    }
}

#[test]
fn blockquote_is_comment() {
    let spans = highlight("> quote text");
    assert_eq!(spans[0].kind, TokenKind::Comment);
    assert_eq!(spans[0].end_byte, 1);
}

#[test]
fn list_marker_is_operator() {
    let spans = highlight("- item");
    assert_eq!(spans[0].kind, TokenKind::Operator);
    assert_eq!(spans[0].end_byte, 1);

    let spans = highlight("* item");
    assert_eq!(spans[0].kind, TokenKind::Operator);

    let spans = highlight("1. item");
    assert_eq!(spans[0].kind, TokenKind::Operator);
    assert_eq!(spans[0].end_byte, 2);
}

#[test]
fn thematic_break_is_punctuation() {
    for sep in ["---", "***", "___"] {
        let spans = highlight(sep);
        assert_eq!(spans[0].kind, TokenKind::Punctuation);
        assert_eq!(spans[0].end_byte, 3);
    }
}

#[test]
fn inline_code_is_string() {
    let spans = highlight("`code` here");
    let code_span = spans
        .iter()
        .find(|s| s.kind == TokenKind::String)
        .expect("code span");
    assert_eq!(
        &"`code` here"[code_span.start_byte..code_span.end_byte],
        "`code`"
    );
}

#[test]
fn bold_and_italic_are_constant() {
    let spans = highlight("**bold** and *italic*");
    let kinds: Vec<TokenKind> = spans.iter().map(|s| s.kind).collect();
    assert!(kinds.contains(&TokenKind::Constant));
}

#[test]
fn strikethrough_is_constant() {
    let spans = highlight("~~strike~~");
    assert!(spans.iter().any(|s| s.kind == TokenKind::Constant));
}

#[test]
fn link_label_is_type_url_is_string() {
    let spans = highlight("[meow](https://example.com)");
    assert!(spans.iter().any(|s| s.kind == TokenKind::Type));
    assert!(spans.iter().any(|s| s.kind == TokenKind::String));
}

#[test]
fn html_tag_is_keyword_attr_property_val_string() {
    let spans = highlight(r#"<div align="center">"#);
    assert!(spans.iter().any(|s| s.kind == TokenKind::Keyword));
    assert!(spans.iter().any(|s| s.kind == TokenKind::Property));
    assert!(spans.iter().any(|s| s.kind == TokenKind::String));
}

#[test]
fn fenced_code_fence_is_string() {
    let spans = highlight("```rust");
    assert_eq!(spans[0].kind, TokenKind::String);
    assert_eq!(spans[0].end_byte, 3);
}

#[test]
fn spans_are_well_formed_and_fully_cover() {
    let line = "# Heading **bold** `code` [link](url) > quote";
    let spans = highlight(line);
    let mut covered = 0usize;
    for s in &spans {
        assert!(s.start_byte < s.end_byte, "empty span: {:?}", s);
        assert!(s.end_byte <= line.len(), "span beyond line: {:?}", s);
        assert!(line.is_char_boundary(s.start_byte));
        assert!(line.is_char_boundary(s.end_byte));
        assert_eq!(s.start_byte, covered, "gap in spans: {:?}", s);
        covered = s.end_byte;
    }
    assert_eq!(covered, line.len());
}

#[test]
fn adversarial_markdown_never_panics() {
    let inputs = [
        "",
        "   ",
        "*",
        "**",
        "***",
        "****",
        "[",
        "[]",
        "[]()",
        "[label]",
        "[label](",
        "[label](url",
        "<",
        "<>",
        "<div",
        "<div>",
        "</div>",
        "<br/>",
        "`",
        "``",
        "```",
        "~~",
        "~~~",
        "*a*b*c*",
        "**a**b**c**",
        "~~a~~b~~c~~",
        "#",
        "####### too many",
        "---not break",
        "---   break   ",
        "- item",
        "-  item",
        "1.item",
        "1. item",
        "10. item",
        "🚀 emoji 🚀 # heading",
        "mixed **bold** and *italic* ~~strike~~ `code` [link](url) <b attr=\"val\">",
    ];
    for input in inputs {
        let spans = highlight(input);
        let mut covered = 0usize;
        for s in &spans {
            assert!(s.start_byte < s.end_byte);
            assert!(s.end_byte <= input.len());
            assert!(input.is_char_boundary(s.start_byte));
            assert!(input.is_char_boundary(s.end_byte));
            assert_eq!(s.start_byte, covered);
            covered = s.end_byte;
        }
        assert_eq!(covered, input.len());
    }
}
