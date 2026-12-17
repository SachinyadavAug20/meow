/// Pure-Rust Markdown AST parser and block/span data model.
///
/// Parses CommonMark-ish Markdown into typed blocks/spans with zero external
/// dependencies (no `pulldown-cmark`). Sufficient for rich previews of
/// headings, paragraphs, fenced code blocks, blockquotes, lists (including
/// task checkboxes), tables, images, thematic breaks, and inline bold /
/// italic / code / strikethrough / links.
///
/// Block-parsing logic lives in `markdown_blocks.rs`; inline-span parsing
/// lives in `markdown_inline.rs`. This split keeps each file under the 300 LOC
/// cap.
use std::fmt;

use crate::markdown_blocks::try_block;

/// A parsed Markdown document: an ordered list of blocks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MarkdownDoc {
    pub blocks: Vec<MarkdownBlock>,
}

impl MarkdownDoc {
    /// Parse Markdown source into a [`MarkdownDoc`] (always terminates).
    pub fn parse(src: &str) -> Result<Self, String> {
        parse_markdown(src)
    }
}

/// A block-level Markdown element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownBlock {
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
        blocks: Vec<MarkdownBlock>,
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

/// An inline span of Markdown content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownSpan {
    Text(String),
    Bold { spans: Vec<MarkdownSpan> },
    Italic { spans: Vec<MarkdownSpan> },
    Code(String),
    Strikethrough { spans: Vec<MarkdownSpan> },
    Link { label: String, url: String },
}

impl fmt::Display for MarkdownSpan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MarkdownSpan::Text(s) => write!(f, "{s}"),
            MarkdownSpan::Bold { spans } => {
                write!(f, "**")?;
                for s in spans {
                    write!(f, "{s}")?;
                }
                write!(f, "**")
            }
            MarkdownSpan::Italic { spans } => {
                write!(f, "*")?;
                for s in spans {
                    write!(f, "{s}")?;
                }
                write!(f, "*")
            }
            MarkdownSpan::Code(s) => write!(f, "`{s}`"),
            MarkdownSpan::Strikethrough { spans } => {
                write!(f, "~~")?;
                for s in spans {
                    write!(f, "{s}")?;
                }
                write!(f, "~~")
            }
            MarkdownSpan::Link { label, url } => write!(f, "[{label}]({url})"),
        }
    }
}

/// Parse Markdown source into a [`MarkdownDoc`].
///
/// Always terminates: every loop iteration advances the line cursor, and the
/// block count is capped at [`markdown_blocks::MAX_BLOCKS`]. Returns an error
/// instead of panicking on over-large or deeply nested input.
pub fn parse_markdown(src: &str) -> Result<MarkdownDoc, String> {
    let mut doc = MarkdownDoc::default();
    let lines: Vec<&str> = src.split('\n').collect();
    let mut i = 0;
    let mut blocks = 0usize;
    while i < lines.len() {
        if blocks >= crate::markdown_blocks::MAX_BLOCKS {
            return Err(format!(
                "markdown too large: exceeded {} blocks",
                crate::markdown_blocks::MAX_BLOCKS
            ));
        }
        match try_block(&lines, &mut i)? {
            Some(block) => {
                // Never push empty/whitespace-only blocks into the doc — they
                // would render as phantom empty pills/boxes in the preview.
                if is_empty_block(&block) {
                    i += 1;
                    continue;
                }
                blocks += 1;
                doc.blocks.push(block);
            }
            None => i += 1,
        }
    }
    Ok(doc)
}

/// Returns `true` for blocks that contain no visible content (empty paragraph,
/// empty code block, empty blockquote, or empty list) and should be dropped.
fn is_empty_block(block: &MarkdownBlock) -> bool {
    match block {
        MarkdownBlock::Paragraph { spans } => spans_is_empty(spans),
        MarkdownBlock::CodeBlock { code, .. } => code.trim().is_empty(),
        MarkdownBlock::Blockquote { blocks } => blocks.is_empty(),
        MarkdownBlock::List { items, .. } => items.is_empty(),
        _ => false,
    }
}

/// `true` when every span renders no visible glyphs (empty or whitespace-only
/// text with no nested visible content).
fn spans_is_empty(spans: &[MarkdownSpan]) -> bool {
    if spans.is_empty() {
        return true;
    }
    spans.iter().all(|s| match s {
        MarkdownSpan::Text(t) => t.trim().is_empty(),
        MarkdownSpan::Code(c) => c.trim().is_empty(),
        MarkdownSpan::Bold { spans }
        | MarkdownSpan::Italic { spans }
        | MarkdownSpan::Strikethrough { spans } => spans_is_empty(spans),
        // A link with a non-empty label is visible; an empty label is not.
        MarkdownSpan::Link { label, .. } => label.trim().is_empty(),
    })
}
