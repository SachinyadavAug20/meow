use crate::markdown::*;

#[test]
fn headings() {
    let doc = parse_markdown("# Hello\n## World\n");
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
    let doc = parse_markdown("```mermaid\ngraph TD\nA --> B\n```\n");
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::CodeBlock { lang, .. } if lang == "mermaid"
    ));
}

#[test]
fn task_list() {
    let doc = parse_markdown("- [x] done\n- [ ] todo\n");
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
    let doc = parse_markdown("| a | b |\n|---|---|\n| 1 | 2 |\n");
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::Table { headers, rows }
        if headers == vec!["a".to_string(), "b".to_string()]
            && rows.len() == 1
    ));
}

#[test]
fn inline_bold_italic_code_link() {
    let doc = parse_markdown("**b** *i* `c` ~~s~~ [l](u)\n");
    assert!(
        matches!(doc.blocks[0].clone(), MarkdownBlock::Paragraph { spans } if {
            let s: String = spans.iter().map(|s| s.to_string()).collect();
            s == "**b** *i* `c` ~~s~~ [l](u)"
        })
    );
}

#[test]
fn thematic_break() {
    let doc = parse_markdown("---\n");
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::ThematicBreak
    ));
}

#[test]
fn blockquote() {
    let doc = parse_markdown("> quoted\n> more\n");
    assert!(matches!(
        doc.blocks[0].clone(),
        MarkdownBlock::Blockquote { blocks } if !blocks.is_empty()
    ));
}
