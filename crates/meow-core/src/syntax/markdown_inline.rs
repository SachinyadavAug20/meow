//! Inline Markdown token highlighting.
//!
//! Handles `**bold**`, `*italic*`, `~~strike~~`, inline `` `code` ``,
//! `[label](url)` links, and `<tag attr="val">` HTML tags. Everything else is
//! left for the caller to fill with `Plain`.

use super::{HighlightSpan, TokenKind};

/// Highlight inline constructs within a line of text (no line-start handling).
///
/// Covers `**bold**`, `*italic*`, `~~strike~~`, inline `` `code` ``,
/// `[label](url)` links, and `<tag attr="val">` HTML tags.
pub(crate) fn highlight_inline(line: &str) -> Vec<HighlightSpan> {
    let bytes = line.as_bytes();
    let n = bytes.len();
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let mut i = 0;

    while i < n {
        // Inline code: `` `...` `` (backtick, not at line start).
        if bytes[i] == b'`' {
            let start = i;
            let mut j = i + 1;
            while j < n && bytes[j] != b'`' {
                j += 1;
            }
            if j < n {
                spans.push(HighlightSpan::new(start, j + 1, TokenKind::String));
                i = j + 1;
                continue;
            }
            spans.push(HighlightSpan::new(i, i + 1, TokenKind::Plain));
            i += 1;
            continue;
        }

        // Strikethrough: `~~...~~`.
        if i + 1 < n && bytes[i] == b'~' && bytes[i + 1] == b'~' {
            let start = i;
            let mut j = i + 2;
            while j + 1 < n && !(bytes[j] == b'~' && bytes[j + 1] == b'~') {
                j += 1;
            }
            if j + 1 < n {
                spans.push(HighlightSpan::new(start, j + 2, TokenKind::Constant));
                i = j + 2;
                continue;
            }
            spans.push(HighlightSpan::new(i, i + 1, TokenKind::Plain));
            i += 1;
            continue;
        }

        // Bold: `**...**`.
        if i + 1 < n && bytes[i] == b'*' && bytes[i + 1] == b'*' {
            let start = i;
            let mut j = i + 2;
            while j + 1 < n && !(bytes[j] == b'*' && bytes[j + 1] == b'*') {
                j += 1;
            }
            if j + 1 < n {
                spans.push(HighlightSpan::new(start, j + 2, TokenKind::Constant));
                i = j + 2;
                continue;
            }
            spans.push(HighlightSpan::new(i, i + 1, TokenKind::Plain));
            i += 1;
            continue;
        }

        // Italic: `*...*` (single `*`, not `**`).
        if bytes[i] == b'*' {
            let start = i;
            let mut j = i + 1;
            while j < n && bytes[j] != b'*' {
                j += 1;
            }
            if j < n && j > start + 1 {
                spans.push(HighlightSpan::new(start, j + 1, TokenKind::Constant));
                i = j + 1;
                continue;
            }
            spans.push(HighlightSpan::new(i, i + 1, TokenKind::Plain));
            i += 1;
            continue;
        }

        // Link: `[label](url)`.
        if bytes[i] == b'[' {
            if let Some((label_end, url_end)) = find_link(bytes, i) {
                spans.push(HighlightSpan::new(i, label_end, TokenKind::Type));
                spans.push(HighlightSpan::new(label_end, url_end, TokenKind::String));
                i = url_end;
                continue;
            }
            spans.push(HighlightSpan::new(i, i + 1, TokenKind::Plain));
            i += 1;
            continue;
        }

        // HTML tag: `<tag ...>`, `</tag>`, `<br/>`.
        if bytes[i] == b'<' {
            if let Some(end) = find_html_tag_end(bytes, i) {
                let name_end = tag_name_end(bytes, i + 1, end);
                spans.push(HighlightSpan::new(i, name_end, TokenKind::Keyword));
                let mut k = name_end;
                while k < end {
                    while k < end && bytes[k].is_ascii_whitespace() {
                        k += 1;
                    }
                    if k >= end {
                        break;
                    }
                    let attr_start = k;
                    while k < end
                        && !bytes[k].is_ascii_whitespace()
                        && bytes[k] != b'='
                        && bytes[k] != b'>'
                    {
                        k += 1;
                    }
                    if k > attr_start {
                        spans.push(HighlightSpan::new(attr_start, k, TokenKind::Property));
                    }
                    // End of tag: `>` closes the tag, stop scanning attributes.
                    if k < end && bytes[k] == b'>' {
                        break;
                    }
                    if k < end && bytes[k] == b'=' {
                        k += 1;
                        while k < end && bytes[k].is_ascii_whitespace() {
                            k += 1;
                        }
                        if k < end && (bytes[k] == b'"' || bytes[k] == b'\'') {
                            let quote = bytes[k];
                            k += 1;
                            let val_start = k;
                            while k < end && bytes[k] != quote {
                                k += 1;
                            }
                            if k < end {
                                spans.push(HighlightSpan::new(val_start, k, TokenKind::String));
                                k += 1;
                            }
                        }
                    }
                }
                i = end;
                continue;
            }
            spans.push(HighlightSpan::new(i, i + 1, TokenKind::Plain));
            i += 1;
            continue;
        }

        i += 1;
    }

    spans
}

/// Find a `[label](url)` link starting at index `i` (bytes[i] == b'[').
/// Returns (byte index after `]`, byte index after `)`).
fn find_link(bytes: &[u8], i: usize) -> Option<(usize, usize)> {
    let n = bytes.len();
    let mut j = i + 1;
    let mut bracket_depth = 1usize;
    while j < n && bracket_depth > 0 {
        match bytes[j] {
            b'[' => bracket_depth += 1,
            b']' => {
                bracket_depth -= 1;
                if bracket_depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        j += 1;
    }
    if j >= n || bracket_depth != 0 {
        return None;
    }
    let label_end = j + 1;
    if label_end >= n || bytes[label_end] != b'(' {
        return None;
    }
    let mut k = label_end + 1;
    let mut paren_depth = 1usize;
    while k < n && paren_depth > 0 {
        match bytes[k] {
            b'(' => paren_depth += 1,
            b')' => {
                paren_depth -= 1;
                if paren_depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        k += 1;
    }
    if k >= n || paren_depth != 0 {
        return None;
    }
    let url_end = k + 1;
    Some((label_end, url_end))
}

/// Find the end of an HTML tag starting at index `i` (bytes[i] == b'<').
fn find_html_tag_end(bytes: &[u8], i: usize) -> Option<usize> {
    let n = bytes.len();
    if i + 1 >= n {
        return None;
    }
    if !bytes[i + 1].is_ascii_alphabetic() && bytes[i + 1] != b'/' {
        return None;
    }
    let mut j = i + 1;
    while j < n && bytes[j] != b'>' {
        j += 1;
    }
    if j >= n {
        return None;
    }
    Some(j + 1)
}

/// End of the tag name within `<tag ...>`.
fn tag_name_end(bytes: &[u8], start: usize, end: usize) -> usize {
    let mut k = start;
    while k < end
        && !bytes[k].is_ascii_whitespace()
        && bytes[k] != b'/'
        && bytes[k] != b'>'
        && bytes[k] != b'='
    {
        k += 1;
    }
    k
}
