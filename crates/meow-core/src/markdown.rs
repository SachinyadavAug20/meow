/// Pure-Rust Markdown AST parser and block/span data model.
///
/// Parses CommonMark-ish Markdown into typed blocks/spans with zero external
/// dependencies (no `pulldown-cmark`). Sufficient for rich previews of
/// headings, paragraphs, fenced code blocks, blockquotes, lists (including
/// task checkboxes), tables, images, thematic breaks, and inline bold /
/// italic / code / strikethrough / links.
use std::fmt;

/// A parsed Markdown document: an ordered list of blocks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MarkdownDoc {
    pub blocks: Vec<MarkdownBlock>,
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
pub fn parse_markdown(src: &str) -> MarkdownDoc {
    let mut doc = MarkdownDoc::default();
    let lines: Vec<&str> = src.split('\n').collect();
    let mut i = 0;
    while i < lines.len() {
        if let Some(block) = try_block(&lines, &mut i) {
            doc.blocks.push(block);
        } else {
            i += 1;
        }
    }
    doc
}

/// Try to parse a block starting at `lines[i]`, advancing `i` past the block.
/// Returns `None` for blank lines that should be skipped.
fn try_block(lines: &[&str], i: &mut usize) -> Option<MarkdownBlock> {
    let line = lines[*i];

    // Thematic break.
    if crate::markdown_inline::is_thematic_break(line) {
        *i += 1;
        return Some(MarkdownBlock::ThematicBreak);
    }

    // ATX heading.
    if let Some((level, text)) = parse_atx_heading(line) {
        *i += 1;
        return Some(MarkdownBlock::Heading {
            level,
            spans: crate::markdown_inline::parse_inline(text),
        });
    }

    // Fenced code block.
    if let Some((lang, code, end)) = try_fenced_code(lines, *i) {
        *i = end;
        return Some(MarkdownBlock::CodeBlock { lang, code });
    }

    // Blockquote.
    if line.starts_with('>') {
        let mut blocks = Vec::new();
        let mut inner_lines: Vec<String> = Vec::new();
        let mut j = *i;
        while j < lines.len() {
            let l = lines[j];
            if l.starts_with('>') {
                inner_lines.push(l.trim_start_matches('>').trim_start().to_string());
                j += 1;
            } else if l.trim().is_empty() {
                j += 1;
                if j < lines.len() && lines[j].starts_with('>') {
                    continue;
                }
                break;
            } else {
                break;
            }
        }
        *i = j;
        let inner = inner_lines.join("\n");
        if !inner.trim().is_empty() {
            blocks = parse_markdown(&inner).blocks;
        }
        return Some(MarkdownBlock::Blockquote { blocks });
    }

    // List.
    if let Some((ordered, _marker_len)) = crate::markdown_inline::parse_list_marker(line) {
        let mut items: Vec<ListItem> = Vec::new();
        let mut j = *i;
        while j < lines.len() {
            let l = lines[j];
            if l.trim().is_empty() {
                j += 1;
                if j < lines.len()
                    && (lines[j].starts_with('-')
                        || lines[j].starts_with('*')
                        || crate::markdown_inline::parse_list_marker(lines[j]).is_some())
                {
                    continue;
                }
                break;
            }
            if let Some((checked, content)) = crate::markdown_inline::parse_list_item(l) {
                items.push(ListItem {
                    checked,
                    spans: crate::markdown_inline::parse_inline(content),
                });
                j += 1;
                continue;
            }
            break;
        }
        *i = j;
        return Some(MarkdownBlock::List { ordered, items });
    }

    // Table (row followed by a separator row).
    if *i + 1 < lines.len() && crate::markdown_inline::is_table_separator(lines[*i + 1]) {
        let headers = crate::markdown_inline::parse_table_row(line);
        let mut j = *i + 2;
        let mut rows: Vec<Vec<String>> = Vec::new();
        while j < lines.len() {
            let l = lines[j];
            if l.trim().is_empty() {
                break;
            }
            if l.contains('|') {
                rows.push(crate::markdown_inline::parse_table_row(l));
                j += 1;
            } else {
                break;
            }
        }
        *i = j;
        return Some(MarkdownBlock::Table { headers, rows });
    }

    // Paragraph: consume consecutive non-blank, non-block lines.
    if !line.trim().is_empty() {
        let mut paras: Vec<String> = vec![line.to_string()];
        let mut j = *i + 1;
        while j < lines.len() {
            let l = lines[j];
            if l.trim().is_empty()
                || crate::markdown_inline::is_thematic_break(l)
                || parse_atx_heading(l).is_some()
                || try_fenced_code(lines, j).is_some()
                || l.starts_with('>')
                || crate::markdown_inline::parse_list_marker(l).is_some()
                || (j + 1 < lines.len() && crate::markdown_inline::is_table_separator(lines[j + 1]))
            {
                break;
            }
            paras.push(l.to_string());
            j += 1;
        }
        *i = j;
        return Some(MarkdownBlock::Paragraph {
            spans: crate::markdown_inline::parse_inline(&paras.join(" ")),
        });
    }

    *i += 1;
    None
}

/// ATX heading `#`..`######` (level 1-6).
fn parse_atx_heading(line: &str) -> Option<(u8, &str)> {
    let mut level = 0u8;
    for ch in line.chars() {
        if ch == '#' && level < 6 {
            level += 1;
        } else {
            break;
        }
    }
    if level == 0 {
        return None;
    }
    let rest = line[level as usize..].trim_start();
    if rest.is_empty() && !line[level as usize..].trim().is_empty() {
        return None;
    }
    Some((level, rest))
}

/// Fenced code block ``` or ~~~. Returns (lang, code, index_after_block).
fn try_fenced_code(lines: &[&str], i: usize) -> Option<(String, String, usize)> {
    let line = lines[i];
    let trimmed = line.trim();
    let fence_len = crate::markdown_inline::fence_prefix_len(trimmed)?;
    if fence_len < 3 {
        return None;
    }
    let lang = trimmed[fence_len..].trim().to_string();
    let mut j = i + 1;
    let mut code_lines: Vec<&str> = Vec::new();
    while j < lines.len() {
        let l = lines[j];
        let t = l.trim();
        if let Some(run) = crate::markdown_inline::fence_prefix_len(t) {
            let first = t.chars().next()?;
            if run >= fence_len && (first == '`' || first == '~') {
                return Some((lang, code_lines.join("\n"), j + 1));
            }
        }
        code_lines.push(l);
        j += 1;
    }
    Some((lang, code_lines.join("\n"), lines.len()))
}
