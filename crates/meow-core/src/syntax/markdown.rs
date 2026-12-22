//! Native Markdown syntax highlighter for `meow-core`.
//!
//! Stateless, line-by-line tokenizer (no tree-sitter, no external deps).
//! Handles ATX headings, blockquotes, list markers, thematic breaks, fenced
//! code fences, and delegates inline constructs to `markdown_inline`.
//!
//! Because the `SyntaxHighlighter` trait is stateless per line, fenced code
//! block *contents* between opening/closing fences render as `Plain`; only the
//! fence markers themselves are colored.

use super::{HighlightSpan, TokenKind};
use crate::syntax::markdown_inline::highlight_inline;

/// Highlight a single line of Markdown.
///
/// Returns spans covering the whole line with no gaps (every character is
/// either `Plain` or a more specific kind). Spans are non-overlapping and
/// ordered by `start_byte`.
pub fn highlight(line: &str) -> Vec<HighlightSpan> {
    let bytes = line.as_bytes();
    let n = bytes.len();

    // --- Line-start (block-level) constructs ------------------------------

    // ATX heading: 1-6 `#` at line start (the heading token covers only the `#`s;
    // the optional following space is handled by inline highlighting as Plain).
    if let Some((kind, end)) = heading_prefix(bytes) {
        let mut spans = vec![HighlightSpan::new(0, end, kind)];
        let rest = &line[end..];
        if !rest.is_empty() {
            let mut inline = highlight_inline(rest);
            offset_spans(&mut inline, end);
            spans.extend(inline);
        }
        return finalize(spans, n);
    }

    // Blockquote: `>` at line start (the comment token covers only the `>`;
    // the optional following space is Plain).
    if n > 0 && bytes[0] == b'>' {
        let end = 1;
        let mut spans = vec![HighlightSpan::new(0, end, TokenKind::Comment)];
        let rest = &line[end..];
        if !rest.is_empty() {
            let mut inline = highlight_inline(rest);
            offset_spans(&mut inline, end);
            spans.extend(inline);
        }
        return finalize(spans, n);
    }

    // Thematic break: `---` / `***` / `___` at line start (optional trailing spaces).
    if let Some(end) = thematic_break_prefix(bytes) {
        return finalize(vec![HighlightSpan::new(0, end, TokenKind::Punctuation)], n);
    }

    // List marker: `-` / `*` / `+` or `1.` at line start (optionally followed by a space).
    if let Some(end) = list_marker_prefix(bytes) {
        let mut spans = vec![HighlightSpan::new(0, end, TokenKind::Operator)];
        let rest = &line[end..];
        if !rest.is_empty() {
            let mut inline = highlight_inline(rest);
            offset_spans(&mut inline, end);
            spans.extend(inline);
        }
        return finalize(spans, n);
    }

    // Fenced code block marker: ``` or ~~~ at line start.
    if let Some(end) = code_fence_prefix(bytes) {
        return finalize(vec![HighlightSpan::new(0, end, TokenKind::String)], n);
    }

    // --- Default: inline-only highlighting --------------------------------
    finalize(highlight_inline(line), n)
}

/// Add `offset` to every span's byte positions (used when inline-highlighting
/// a substring that starts at a non-zero byte offset).
fn offset_spans(spans: &mut [HighlightSpan], offset: usize) {
    for s in spans.iter_mut() {
        s.start_byte += offset;
        s.end_byte += offset;
    }
}

/// Ensure `spans` covers `[0, n)` fully: sort, fill gaps with `Plain`, then
/// coalesce adjacent same-kind spans.
fn finalize(mut spans: Vec<HighlightSpan>, n: usize) -> Vec<HighlightSpan> {
    if n == 0 {
        return Vec::new();
    }
    spans.sort_by_key(|s| s.start_byte);
    let mut out: Vec<HighlightSpan> = Vec::new();
    let mut cursor = 0usize;

    for s in spans {
        if s.end_byte <= s.start_byte {
            continue;
        }
        let start = s.start_byte.min(n);
        let end = s.end_byte.min(n);
        if start >= end {
            continue;
        }
        if start > cursor {
            out.push(HighlightSpan::new(cursor, start, TokenKind::Plain));
            cursor = start;
        }
        if start < cursor {
            continue;
        }
        out.push(HighlightSpan::new(start, end, s.kind));
        cursor = end;
    }
    if cursor < n {
        out.push(HighlightSpan::new(cursor, n, TokenKind::Plain));
    }

    let mut coalesced: Vec<HighlightSpan> = Vec::new();
    for s in out {
        if let Some(last) = coalesced.last_mut()
            && last.kind == s.kind
            && last.end_byte == s.start_byte
        {
            last.end_byte = s.end_byte;
            continue;
        }
        coalesced.push(s);
    }
    coalesced
}

/// Heading prefix: 1-6 `#` at start, returns (kind, byte_end_after_prefix).
/// Covers only the `#`s; the optional following space is Plain.
fn heading_prefix(bytes: &[u8]) -> Option<(TokenKind, usize)> {
    let mut count = 0usize;
    while count < bytes.len() && count < 6 && bytes[count] == b'#' {
        count += 1;
    }
    if count == 0 {
        return None;
    }
    Some((TokenKind::Heading, count))
}

/// Thematic break prefix: `---` / `***` / `___` (3+ identical, optional trailing spaces).
fn thematic_break_prefix(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 3 {
        return None;
    }
    let ch = bytes[0];
    if ch != b'-' && ch != b'*' && ch != b'_' {
        return None;
    }
    let mut count = 0usize;
    while count < bytes.len() && bytes[count] == ch {
        count += 1;
    }
    if count < 3 {
        return None;
    }
    let mut k = count;
    while k < bytes.len() && bytes[k] == b' ' {
        k += 1;
    }
    if k == bytes.len() { Some(count) } else { None }
}

/// List marker prefix: `-`/`*`/`+` or `1.` at line start. Covers only the
/// marker itself; the optional following space is Plain.
fn list_marker_prefix(bytes: &[u8]) -> Option<usize> {
    if bytes.is_empty() {
        return None;
    }
    match bytes[0] {
        b'-' | b'*' | b'+' => Some(1),
        b'0'..=b'9' => {
            let mut j = 0;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > 0 && j < bytes.len() && bytes[j] == b'.' {
                Some(j + 1)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Fenced code block marker: ``` or ~~~ at line start.
fn code_fence_prefix(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 3 {
        return None;
    }
    let ch = bytes[0];
    if ch != b'`' && ch != b'~' {
        return None;
    }
    let mut count = 0usize;
    while count < bytes.len() && bytes[count] == ch {
        count += 1;
    }
    if count < 3 {
        return None;
    }
    Some(count)
}
