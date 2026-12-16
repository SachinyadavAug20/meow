use std::time::Instant;

use crate::markdown::*;

/// The README.md and CONTRIBUTING.md contain HTML tables, image tags,
/// shields.io badge URLs, and nested link/badge markup. Parsing either must
/// complete quickly with no infinite loop and must never return an error.
#[test]
fn readme_and_contributing_parse_fast() -> Result<(), String> {
    for (path, src) in [
        ("../../../README.md", include_str!("../../../README.md")),
        (
            "../../../CONTRIBUTING.md",
            include_str!("../../../CONTRIBUTING.md"),
        ),
    ] {
        let start = Instant::now();
        let doc = MarkdownDoc::parse(src)?;
        let elapsed = start.elapsed();
        assert!(
            elapsed < std::time::Duration::from_millis(20),
            "{path} parse took {elapsed:?}, must be < 20ms with no infinite loop"
        );
        assert!(!doc.blocks.is_empty(), "{path} produced no Markdown blocks");
    }
    Ok(())
}

#[test]
fn headings() {
    let doc = parse_markdown("# Hello\n## World\n").unwrap();
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::Heading { level: 1, .. }
    ));
    assert!(matches!(
        doc.blocks[1].clone(),
        MarkdownBlock::Heading { level: 2, .. }
    ));
}

#[test]
fn fenced_code_mermaid() {
    let doc = parse_markdown("```mermaid\ngraph TD\nA --> B\n```\n").unwrap();
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::CodeBlock { lang, .. } if lang == "mermaid"
    ));
}

#[test]
fn task_list() {
    let doc = parse_markdown("- [x] done\n- [ ] todo\n").unwrap();
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::List { ordered: false, items }
        if items.len() == 2
            && items[0].checked == Some(true)
            && items[1].checked == Some(false)
    ));
}

#[test]
fn table() {
    let doc = parse_markdown("| a | b |\n|---|---|\n| 1 | 2 |\n").unwrap();
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::Table { headers, rows }
        if headers == vec!["a".to_string(), "b".to_string()]
            && rows.len() == 1
    ));
}

#[test]
fn inline_bold_italic_code_link() {
    let doc = parse_markdown("**b** *i* `c` ~~s~~ [l](u)\n").unwrap();
    assert!(
        matches!(doc.blocks[0].clone(), MarkdownBlock::Paragraph { spans } if {
            let s: String = spans.iter().map(|s| s.to_string()).collect();
            s == "**b** *i* `c` ~~s~~ [l](u)"
        })
    );
}

#[test]
fn thematic_break() {
    let doc = parse_markdown("---\n").unwrap();
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::ThematicBreak
    ));
}

#[test]
fn blockquote() {
    let doc = parse_markdown("> quoted\n> more\n").unwrap();
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::Blockquote { blocks } if !blocks.is_empty()
    ));
}

#[test]
fn inline_unmatched_special_chars_never_hang() {
    use crate::markdown_inline::parse_inline;

    // Every one of these must terminate (no infinite loop, no UTF-8 panic)
    // and produce at least one span.
    for text in [
        "[",
        "`",
        "*",
        "**",
        "~~",
        "*",  // trailing lone star
        "*a", // star then char, no closing star
        "[unclosed",
        "`unclosed",
        "~~unclosed",
        "a [ b ` c * d ~~ e",
    ] {
        let spans = parse_inline(text);
        assert!(!spans.is_empty(), "empty spans for input {:?}", text);
    }
}

#[test]
fn inline_utf8_before_special_char() {
    use crate::markdown_inline::parse_inline;

    // Multi-byte UTF-8 text preceding a special char must not panic on a
    // non-char-boundary byte slice.
    let spans = parse_inline("• — [link](url) `code` *italic*");
    let joined: String = spans.iter().map(|s| s.to_string()).collect();
    assert!(joined.contains("•"), "UTF-8 text lost: {joined:?}");
    assert!(joined.contains("—"), "UTF-8 em-dash lost: {joined:?}");
    assert!(
        joined.contains("[link](url)"),
        "link lost after UTF-8 prefix: {joined:?}"
    );
}

#[test]
fn inline_nested_link_and_badge_markup() {
    // Shields.io-style badge URLs and nested links appear in README.md and
    // must parse without looping.
    let doc = parse_markdown(
        "[![Rust](https://img.shields.io/badge/Rust-1.87+-8A2BE2)](https://rust-lang.org)\n\
         See [the [nested] guide](https://example.com)\n",
    )
    .unwrap();
    assert!(!doc.blocks.is_empty());
}

#[test]
fn parse_markdown_empty_input_ok() {
    let doc = parse_markdown("").unwrap();
    assert!(doc.blocks.is_empty());
    let doc = parse_markdown("\n\n   \n").unwrap();
    assert!(doc.blocks.is_empty());
}

#[test]
fn parse_markdown_too_many_blocks_returns_err() {
    // 25,000 isolated blocks exceeds the MAX_BLOCKS cap (20,000): parsing must
    // return an error rather than loop or grow without bound.
    let src = std::iter::repeat("x")
        .take(25_000)
        .collect::<Vec<_>>()
        .join("\n\n");
    let result = parse_markdown(&src);
    assert!(result.is_err(), "expected Err when exceeding the block cap");
    let err = result.unwrap_err();
    assert!(err.contains("blocks"), "unexpected error message: {err}");
}
