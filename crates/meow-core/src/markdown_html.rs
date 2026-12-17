//! Raw HTML block handling for the Markdown parser.
//!
//! README-style HTML (`<div align="center">`, `<picture>`, `<img>`,
//! `<h1>`–`<h6>`, `<a>`, `<b>`, `<i>`) is converted into structured Markdown
//! blocks/spans or dropped, so raw HTML tags never leak into the preview as
//! literal text. Kept separate from `markdown_blocks.rs` to stay under the
//! file-size cap.

use crate::markdown::MarkdownBlock;
use crate::markdown_inline::parse_inline;

/// Try to parse a single line of raw HTML as a Markdown block.
///
/// Returns `None` for layout-only wrapper tags (which are dropped) and for
/// HTML that doesn't map to a supported construct. Returns `Some` for images
/// and headings.
pub(crate) fn try_html_block(line: &str) -> Option<MarkdownBlock> {
    let trimmed = line.trim();
    if !trimmed.starts_with('<') {
        return None;
    }
    // Comments, doctype, CDATA, and processing instructions: drop.
    if trimmed.starts_with("<!") || trimmed.starts_with("<?") {
        return None;
    }
    // Closing tags and layout-only wrappers: drop entirely.
    if is_html_wrapper(trimmed) {
        return None;
    }
    // Image tag: `<img src="..." alt="..." ...>`.
    // Remote (https://) shields.io badges are skipped — they render as chips,
    // not as image blocks, so no phantom empty pill leaks into the preview.
    if trimmed.starts_with("<img") || trimmed.starts_with("<IMG") {
        if let Some(src) = html_attr(trimmed, "src") {
            if src.starts_with("http://") || src.starts_with("https://") {
                return None;
            }
            return Some(MarkdownBlock::Image {
                alt: html_attr(trimmed, "alt").unwrap_or_default().to_string(),
                src: src.to_string(),
            });
        }
        return None;
    }
    // Headings: `<h1>..<h6>`.
    if let Some((level, content)) = html_heading(trimmed) {
        return Some(MarkdownBlock::Heading {
            level,
            spans: parse_inline(content),
        });
    }
    None
}

/// Returns `true` for HTML tags that carry no semantic content for the
/// preview and should be dropped: closing tags, layout wrappers, and line
/// breaks.
fn is_html_wrapper(trimmed: &str) -> bool {
    let t = trimmed
        .trim_start_matches('<')
        .trim_start_matches('/')
        .trim();
    let name = t.split_whitespace().next().unwrap_or("");
    let name = name.trim_end_matches('>').trim_end_matches('/');
    matches!(
        name,
        "div"
            | "p"
            | "picture"
            | "source"
            | "table"
            | "tr"
            | "td"
            | "th"
            | "thead"
            | "tbody"
            | "br"
            | "hr"
            | "span"
    ) || trimmed.starts_with("</")
}

/// Extract the value of an HTML attribute, e.g. `src="..."` or `src='...'`.
fn html_attr<'a>(trimmed: &'a str, attr: &str) -> Option<&'a str> {
    let pattern = format!("{attr}=\"");
    let start = trimmed.find(&pattern)?;
    let start = start + pattern.len();
    let end = trimmed[start..].find('"')?;
    Some(&trimmed[start..start + end])
}

/// Parse an HTML heading `<hN>content</hN>` (N = 1..=6).
fn html_heading(trimmed: &str) -> Option<(u8, &str)> {
    // Strip the leading `<` and optional `/`.
    let t = trimmed.trim_start_matches('<').trim_start_matches('/');
    // The tag name is the leading run of alphanumeric chars (e.g. `h1` in
    // `<h1>...` or `h1 attr=...`).
    let tag_name = t
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect::<String>();
    let level_str = tag_name.strip_prefix('h')?;
    let level: u8 = level_str.parse().ok()?;
    if !(1..=6).contains(&level) {
        return None;
    }
    // Content lies between the first `>` after the opening tag and the closing
    // `</hN>` tag.
    let after_open = trimmed.find('>')? + 1;
    let close_tag = format!("</h{level}>");
    let close = trimmed[after_open..].find(&close_tag)?;
    let content = &trimmed[after_open..after_open + close];
    Some((level, content))
}
