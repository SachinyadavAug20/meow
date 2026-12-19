//! Markup tokenizer for HTML, XML, Vue, and Svelte.
//! Highlights comments, doctype declarations, tags, attributes, attribute
//! values, and entities into `HighlightSpan`s using the existing `TokenKind`
//! variants.

use super::{HighlightSpan, TokenKind, is_ident_cont, push};

/// Tokenize a single line of markup (HTML/XML/Vue/Svelte).
pub fn highlight(line: &str) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let n = chars.len();
    let bytes_len = line.len();

    let mut idx = 0;
    while idx < n {
        let prev_idx = idx;
        let (i, ch) = chars[idx];
        'scan: {
            // --- HTML/XML comments: <!-- ... --->
            if line[i..].starts_with("<!--") {
                let mut j = idx + 4;
                while j + 2 < n {
                    if line[chars[j].0..].starts_with("-->") {
                        push(&mut spans, i, chars[j].0 + 3, TokenKind::Comment);
                        idx = j + 3;
                        break 'scan;
                    }
                    j += 1;
                }
                push(&mut spans, i, bytes_len, TokenKind::Comment);
                idx = n;
                break 'scan;
            }

            // --- DOCTYPE declaration ---
            if line[i..].starts_with("<!DOCTYPE") {
                let mut j = idx + 1;
                while j < n {
                    if chars[j].1 == '>' {
                        push(&mut spans, i, chars[j].0 + 1, TokenKind::Keyword);
                        idx = j + 1;
                        break 'scan;
                    }
                    j += 1;
                }
                push(&mut spans, i, bytes_len, TokenKind::Keyword);
                idx = n;
                break 'scan;
            }

            // --- CDATA / processing instructions ---
            if line[i..].starts_with("<?") || line[i..].starts_with("<?xml") {
                let mut j = idx + 1;
                while j < n {
                    if chars[j].1 == '?' && j + 1 < n && chars[j + 1].1 == '>' {
                        push(&mut spans, i, chars[j].0 + 2, TokenKind::Keyword);
                        idx = j + 2;
                        break 'scan;
                    }
                    j += 1;
                }
                push(&mut spans, i, bytes_len, TokenKind::Keyword);
                idx = n;
                break 'scan;
            }

            // --- Tags: <tag> </tag> </> <tag/> ---
            if ch == '<' {
                let mut j = idx + 1;
                let mut is_closing = false;
                if j < n && chars[j].1 == '/' {
                    is_closing = true;
                    j += 1;
                }
                // Skip whitespace
                while j < n && chars[j].1.is_whitespace() {
                    j += 1;
                }
                let tag_start = j;
                // Read tag name
                while j < n {
                    let c = chars[j].1;
                    if is_ident_cont(c) || c == '-' || c == ':' || c == '.' {
                        j += 1;
                    } else {
                        break;
                    }
                }
                let tag_end = j;
                // Read until >
                while j < n && chars[j].1 != '>' {
                    j += 1;
                }
                let gt = j;
                if gt < n && chars[gt].1 == '>' {
                    // Tag name
                    if tag_start < tag_end {
                        push(
                            &mut spans,
                            chars[tag_start].0,
                            chars[tag_end].0,
                            TokenKind::Keyword,
                        );
                    }
                    // Closing slash or self-closing
                    if is_closing {
                        push(&mut spans, i + 1, i + 2, TokenKind::Punctuation);
                    }
                    // Check for self-closing />
                    if gt > 0 && chars[gt - 1].1 == '/' {
                        push(&mut spans, gt - 1, gt, TokenKind::Punctuation);
                    }
                    push(
                        &mut spans,
                        chars[gt].0,
                        chars[gt].0 + 1,
                        TokenKind::Punctuation,
                    );
                    idx = gt + 1;
                    break 'scan;
                }
                // Unterminated tag
                push(&mut spans, i, i + 1, TokenKind::Punctuation);
                idx += 1;
                break 'scan;
            }

            // --- Entities: &amp; &lt; &gt; &quot; &apos; &#...; &#x...; ---
            if ch == '&' {
                let mut j = idx + 1;
                while j < n {
                    let c = chars[j].1;
                    if c == ';' {
                        push(&mut spans, i, chars[j].0 + 1, TokenKind::Constant);
                        idx = j + 1;
                        break 'scan;
                    }
                    if !is_ident_cont(c) && c != '#' {
                        break;
                    }
                    j += 1;
                }
                push(&mut spans, i, i + 1, TokenKind::Punctuation);
                idx += 1;
                break 'scan;
            }

            // --- Inside tag: attribute names and values ---
            if ch == '=' {
                // Look backwards for attribute name
                let mut attr_start = idx;
                let mut k = idx;
                while k > 0 {
                    let c = chars[k - 1].1;
                    if is_ident_cont(c) || c == '-' || c == ':' || c == '.' {
                        k -= 1;
                        attr_start = k;
                    } else {
                        break;
                    }
                }
                if attr_start < idx {
                    let attr_end = chars[idx].0;
                    push(
                        &mut spans,
                        chars[attr_start].0,
                        attr_end,
                        TokenKind::Property,
                    );
                }
                // Read attribute value
                let mut j = idx + 1;
                while j < n && chars[j].1.is_whitespace() {
                    j += 1;
                }
                if j < n && (chars[j].1 == '"' || chars[j].1 == '\'') {
                    let quote = chars[j].1;
                    let val_start = chars[j].0 + 1;
                    j += 1;
                    while j < n && chars[j].1 != quote {
                        j += 1;
                    }
                    if j < n && chars[j].1 == quote {
                        push(&mut spans, val_start, chars[j].0, TokenKind::String);
                        push(
                            &mut spans,
                            chars[j].0,
                            chars[j].0 + 1,
                            TokenKind::Punctuation,
                        );
                        idx = j + 1;
                        break 'scan;
                    }
                }
                push(&mut spans, i, i + 1, TokenKind::Operator);
                idx += 1;
                break 'scan;
            }

            // --- Single quotes outside tags (attribute values) ---
            if ch == '\'' {
                let mut j = idx + 1;
                while j < n && chars[j].1 != '\'' {
                    j += 1;
                }
                if j < n {
                    push(&mut spans, i + 1, chars[j].0, TokenKind::String);
                    idx = j + 1;
                    break 'scan;
                }
            }

            push(&mut spans, i, i + ch.len_utf8(), TokenKind::Punctuation);
            idx += 1;
        }
        // Hard termination guard: idx must strictly advance every iteration.
        if idx <= prev_idx {
            idx = prev_idx + 1;
        }
    }

    spans
}

/// Returns `true` if `lang` is a markup language handled by this tokenizer.
pub fn is_markup(lang: crate::Language) -> bool {
    matches!(
        lang,
        crate::Language::Html
            | crate::Language::Xml
            | crate::Language::Vue
            | crate::Language::Svelte
    )
}
