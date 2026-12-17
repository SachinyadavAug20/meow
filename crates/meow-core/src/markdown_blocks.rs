//! Block-level Markdown parsing: headings, fenced code, blockquotes, lists,
//! tables, and paragraphs.
//! All functions live here (rather than in `markdown.rs`) so that
//! `markdown.rs` stays under the 300 LOC file-size cap.
use crate::markdown::{ListItem, MarkdownBlock, MarkdownDoc};
use crate::markdown_html::try_html_block;
use crate::markdown_inline::{
    fence_prefix_len, is_table_separator, is_thematic_break, parse_inline, parse_list_item,
    parse_list_marker, parse_table_row,
};

/// Hard cap on total blocks parsed (top-level + each recursive blockquote) so
/// adversarial or pathological Markdown can never loop or grow without bound.
pub(crate) const MAX_BLOCKS: usize = 20_000;

/// Try to parse a block starting at `lines[i]`, advancing `i` past the block.
/// Returns `None` for blank lines that should be skipped.
///
/// Blank lines return `Ok(None)` without advancing `i`;
/// [`crate::markdown::parse_markdown`] advances by one via its `None => i += 1`
/// arm, so blank lines are consumed one at a time (no double-step).
pub(crate) fn try_block(lines: &[&str], i: &mut usize) -> Result<Option<MarkdownBlock>, String> {
    let line = lines[*i];

    // Thematic break.
    if is_thematic_break(line) {
        *i += 1;
        return Ok(Some(MarkdownBlock::ThematicBreak));
    }

    // Raw HTML block (README-style): convert ``, `<h1>..<h6>`, `<a>`,
    // `<b>`, `<i>` into structured blocks/spans and strip layout-only wrapper
    // tags (`<div>`, `<p>`, `<picture>`, `<source>`, `<table>`, ...), so raw
    // HTML tags never leak into the preview as literal text.
    if line.trim_start().starts_with('<') {
        if let Some(block) = try_html_block(line) {
            *i += 1;
            return Ok(Some(block));
        }
        // Unrecognized HTML: drop the line. Do NOT advance `i` here;
        // `parse_markdown`'s `None => i += 1` arm consumes it once.
        return Ok(None);
    }

    // ATX heading.
    if let Some((level, text)) = parse_atx_heading(line) {
        *i += 1;
        return Ok(Some(MarkdownBlock::Heading {
            level,
            spans: parse_inline(text),
        }));
    }

    // Fenced code block.
    if let Some((lang, code, end)) = try_fenced_code(lines, *i) {
        *i = end;
        return Ok(Some(MarkdownBlock::CodeBlock { lang, code }));
    }

    // Blockquote.
    if line.starts_with('>') {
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
        let blockquote_blocks = if !inner.trim().is_empty() {
            MarkdownDoc::parse(&inner)?.blocks
        } else {
            Vec::new()
        };
        return Ok(Some(MarkdownBlock::Blockquote {
            blocks: blockquote_blocks,
        }));
    }

    // List.
    if let Some((ordered, _marker_len)) = parse_list_marker(line) {
        let mut items: Vec<ListItem> = Vec::new();
        let mut j = *i;
        while j < lines.len() {
            let l = lines[j];
            if l.trim().is_empty() {
                j += 1;
                if j < lines.len()
                    && (lines[j].starts_with('-')
                        || lines[j].starts_with('*')
                        || parse_list_marker(lines[j]).is_some())
                {
                    continue;
                }
                break;
            }
            if let Some((checked, content)) = parse_list_item(l) {
                items.push(ListItem {
                    checked,
                    spans: parse_inline(content),
                });
                j += 1;
                continue;
            }
            break;
        }
        *i = j;
        return Ok(Some(MarkdownBlock::List { ordered, items }));
    }

    // Table (row followed by a separator row). A blank line can never be a
    // table header row, so guard against misreading a blank line followed by
    // `---` (a thematic break) as an empty table — that produced a phantom
    // empty table block rendering as a dark box above `Overview`.
    if !line.trim().is_empty() && *i + 1 < lines.len() && is_table_separator(lines[*i + 1]) {
        let headers = parse_table_row(line);
        let mut j = *i + 2;
        let mut rows: Vec<Vec<String>> = Vec::new();
        while j < lines.len() {
            let l = lines[j];
            if l.trim().is_empty() {
                break;
            }
            if l.contains('|') {
                rows.push(parse_table_row(l));
                j += 1;
            } else {
                break;
            }
        }
        *i = j;
        return Ok(Some(MarkdownBlock::Table { headers, rows }));
    }

    // Paragraph: consume consecutive non-blank, non-block lines.
    if !line.trim().is_empty() {
        let mut paras: Vec<String> = vec![line.to_string()];
        let mut j = *i + 1;
        while j < lines.len() {
            let l = lines[j];
            if l.trim().is_empty()
                || is_thematic_break(l)
                || parse_atx_heading(l).is_some()
                || try_fenced_code(lines, j).is_some()
                || l.starts_with('>')
                || parse_list_marker(l).is_some()
                || (j + 1 < lines.len() && is_table_separator(lines[j + 1]))
            {
                break;
            }
            paras.push(l.to_string());
            j += 1;
        }
        *i = j;
        return Ok(Some(MarkdownBlock::Paragraph {
            spans: parse_inline(&paras.join(" ")),
        }));
    }

    // Blank line: return None without advancing `i`.
    Ok(None)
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
    let fence_len = fence_prefix_len(trimmed)?;
    if fence_len < 3 {
        return None;
    }
    let lang = trimmed[fence_len..].trim().to_string();
    let mut j = i + 1;
    let mut code_lines: Vec<&str> = Vec::new();
    while j < lines.len() {
        let l = lines[j];
        let t = l.trim();
        if let Some(run) = fence_prefix_len(t) {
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
