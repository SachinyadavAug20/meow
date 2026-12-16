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
                blocks += 1;
                doc.blocks.push(block);
            }
            None => i += 1,
        }
    }
    Ok(doc)
}
