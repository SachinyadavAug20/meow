//! Markdown block types and parsing for Luna chat bubbles.
//!
//! Mirrors [`meow_core::MarkdownBlock`] variants so the UI can pattern-match
//! without exposing the core type directly. Parsing uses
//! [`meow_core::markdown::MarkdownDoc::parse`] with a streaming unclosed-fence
//! safeguard.

use meow_core::{MarkdownBlock, MarkdownSpan};

/// One block of an assistant reply — mirrors [`MarkdownBlock`] variants so the
/// UI can pattern-match without exposing the core type directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatBlock {
    Heading {
        level: u8,
        spans: Vec<MarkdownSpan>,
    },
    Paragraph {
        spans: Vec<MarkdownSpan>,
    },
    CodeBlock {
        lang: String,
        code: String,
    },
    Blockquote {
        blocks: Vec<ChatBlock>,
    },
    List {
        ordered: bool,
        items: Vec<ListItem>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Image {
        alt: String,
        src: String,
    },
    ThematicBreak,
}

/// A list item, possibly a task checkbox (`- [x]` / `- [ ]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub checked: Option<bool>,
    pub spans: Vec<MarkdownSpan>,
}

/// Parse `text` into blocks via [`MarkdownDoc::parse`].
///
/// Streaming unclosed-fence safeguard: before parsing, count triple-backtick
/// fence lines; if odd (stream still inside an open code block), append a
/// synthetic "\n```" to a temporary string so in-flight code blocks render
/// live as code cards instead of flickering as raw text.
pub fn parse_chat_blocks(text: &str) -> Vec<ChatBlock> {
    let parse_text = {
        let fence_count = text
            .lines()
            .filter(|l| l.trim_start().starts_with("```"))
            .count();
        if fence_count % 2 == 1 {
            format!("{text}\n```")
        } else {
            text.to_string()
        }
    };

    let doc = meow_core::markdown::MarkdownDoc::parse(&parse_text).unwrap_or_default();
    doc.blocks.into_iter().map(convert_block).collect()
}

fn convert_block(block: MarkdownBlock) -> ChatBlock {
    match block {
        MarkdownBlock::Heading { level, spans } => ChatBlock::Heading { level, spans },
        MarkdownBlock::Paragraph { spans } => ChatBlock::Paragraph { spans },
        MarkdownBlock::CodeBlock { lang, code } => ChatBlock::CodeBlock { lang, code },
        MarkdownBlock::Blockquote { blocks } => ChatBlock::Blockquote {
            blocks: blocks.into_iter().map(convert_block).collect(),
        },
        MarkdownBlock::List { ordered, items } => ChatBlock::List {
            ordered,
            items: items
                .into_iter()
                .map(|item| ListItem {
                    checked: item.checked,
                    spans: item.spans,
                })
                .collect(),
        },
        MarkdownBlock::Table { headers, rows } => ChatBlock::Table { headers, rows },
        MarkdownBlock::Image { alt, src } => ChatBlock::Image { alt, src },
        MarkdownBlock::ThematicBreak => ChatBlock::ThematicBreak,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_table_block() {
        let blocks = parse_chat_blocks(
            "| Crate | Responsibility |\n| --- | --- |\n| meow-core | data model |",
        );
        assert!(matches!(
            &blocks[0],
            ChatBlock::Table { headers, .. } if headers == &["Crate", "Responsibility"]
        ));
    }

    #[test]
    fn parse_heading_block() {
        let blocks = parse_chat_blocks("# Hello\n## Sub");
        assert!(matches!(&blocks[0], ChatBlock::Heading { level: 1, .. }));
        assert!(matches!(&blocks[1], ChatBlock::Heading { level: 2, .. }));
    }

    #[test]
    fn parse_blockquote_block() {
        let blocks = parse_chat_blocks("> quoted text");
        assert!(matches!(&blocks[0], ChatBlock::Blockquote { .. }));
    }

    #[test]
    fn parse_thematic_break() {
        let blocks = parse_chat_blocks("---\ntext");
        assert!(matches!(&blocks[0], ChatBlock::ThematicBreak));
    }

    #[test]
    fn streaming_unclosed_fence_gets_synthetic_close() {
        let blocks = parse_chat_blocks("```rust\nfn main() {}\n");
        assert!(matches!(
            &blocks[0],
            ChatBlock::CodeBlock { lang, .. } if lang == "rust"
        ));
    }
}
