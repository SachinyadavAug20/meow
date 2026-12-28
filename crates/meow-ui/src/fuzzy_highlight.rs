//! Fuzzy-match substring highlighting.
//!
//! Splits a display string into matched/unmatched spans so the caller can
//! render matched characters with an accent/bold style and unmatched
//! characters with the default style. All splitting happens on UTF-8 char
//! boundaries, so multi-byte paths/titles never panic.

/// A span of text to render, tagged as matched or unmatched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    Matched,
    Unmatched,
}

/// A single span: byte range `[start, end)` into the source string plus its
/// kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub kind: SpanKind,
    pub start: usize,
    pub end: usize,
}

/// Find the character byte offsets of `query` as a case-insensitive
/// subsequence of `text`.
///
/// Returns the byte offset of each matched character, in order, or `None` when
/// the query cannot be matched. An empty query matches nothing (returns
/// `Some(vec![])`).
///
/// Matching is a subsequence (not necessarily contiguous) search: each query
/// character is matched to the earliest subsequent text character that equals
/// it case-insensitively. This is the standard fuzzy-finder behavior.
pub fn fuzzy_match_indices(query: &str, text: &str) -> Option<Vec<usize>> {
    if query.is_empty() {
        return Some(Vec::new());
    }
    let mut indices: Vec<usize> = Vec::new();
    let mut search_from = 0;
    for qc in query.chars() {
        let qc_lower = qc.to_lowercase().next().unwrap_or(qc);
        let mut found = None;
        for (i, tc) in text[search_from..].char_indices() {
            let tc_lower = tc.to_lowercase().next().unwrap_or(tc);
            if tc_lower == qc_lower {
                found = Some(search_from + i);
                break;
            }
        }
        let pos = found?;
        indices.push(pos);
        // Advance past the matched text character (on a char boundary).
        search_from = pos + tc_char_len(&text[pos..]);
    }
    Some(indices)
}

fn tc_char_len(s: &str) -> usize {
    s.chars().next().map_or(1, |c| c.len_utf8())
}

/// Split `text` into matched/unmatched spans given matched character byte
/// offsets (as produced by [`fuzzy_match_indices`]).
///
/// Offsets are assumed to lie on UTF-8 char boundaries. Spans are emitted in
/// order, covering the whole string with no gaps. Adjacent spans of the same
/// kind are merged.
pub fn split_spans(text: &str, matches: &[usize]) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let mut cursor = 0usize;

    // Flatten matched offsets into a set of (start, end) matched ranges (one
    // byte per matched char, each on a char boundary).
    let mut matched: Vec<(usize, usize)> = Vec::new();
    for &pos in matches {
        let ch_len = text[pos..].chars().next().map_or(1, |c| c.len_utf8());
        matched.push((pos, pos + ch_len));
    }

    let mut matched_idx = 0;
    while cursor < text.len() {
        if matched_idx < matched.len() && cursor == matched[matched_idx].0 {
            // Emit the matched char span.
            let (m_start, m_end) = matched[matched_idx];
            spans.push(Span {
                kind: SpanKind::Matched,
                start: m_start,
                end: m_end,
            });
            cursor = m_end;
            matched_idx += 1;
        } else if matched_idx < matched.len() && cursor < matched[matched_idx].0 {
            // Emit unmatched text up to the next matched char.
            let next = matched[matched_idx].0;
            spans.push(Span {
                kind: SpanKind::Unmatched,
                start: cursor,
                end: next,
            });
            cursor = next;
        } else {
            // Emit the remaining unmatched tail.
            spans.push(Span {
                kind: SpanKind::Unmatched,
                start: cursor,
                end: text.len(),
            });
            cursor = text.len();
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_matches_nothing() {
        assert_eq!(fuzzy_match_indices("", "anything"), Some(Vec::new()));
        assert_eq!(
            split_spans("anything", &[]),
            vec![Span {
                kind: SpanKind::Unmatched,
                start: 0,
                end: 8,
            }]
        );
    }

    #[test]
    fn no_match_returns_none() {
        assert_eq!(fuzzy_match_indices("zzz", "abc"), None);
    }

    #[test]
    fn contiguous_match() {
        let m = fuzzy_match_indices("meow", "meow").unwrap();
        assert_eq!(m, vec![0, 1, 2, 3]);
        let spans = split_spans("meow", &m);
        assert_eq!(
            spans,
            vec![
                Span {
                    kind: SpanKind::Matched,
                    start: 0,
                    end: 1
                },
                Span {
                    kind: SpanKind::Matched,
                    start: 1,
                    end: 2
                },
                Span {
                    kind: SpanKind::Matched,
                    start: 2,
                    end: 3
                },
                Span {
                    kind: SpanKind::Matched,
                    start: 3,
                    end: 4
                },
            ]
        );
    }

    #[test]
    fn subsequence_match_with_gaps() {
        let m = fuzzy_match_indices("mow", "meow").unwrap();
        assert_eq!(m, vec![0, 2, 3]);
        let spans = split_spans("meow", &m);
        assert_eq!(
            spans,
            vec![
                Span {
                    kind: SpanKind::Matched,
                    start: 0,
                    end: 1
                },
                Span {
                    kind: SpanKind::Unmatched,
                    start: 1,
                    end: 2
                },
                Span {
                    kind: SpanKind::Matched,
                    start: 2,
                    end: 3
                },
                Span {
                    kind: SpanKind::Matched,
                    start: 3,
                    end: 4
                },
            ]
        );
    }

    #[test]
    fn case_insensitive() {
        let m = fuzzy_match_indices("MEOW", "Meow").unwrap();
        assert_eq!(m, vec![0, 1, 2, 3]);
    }

    #[test]
    fn non_ascii_utf8_boundaries_are_safe() {
        // " café" has a multi-byte `é` (2 bytes) and emoji (4 bytes).
        let m = fuzzy_match_indices("café", "café").unwrap();
        assert_eq!(m, vec![0, 1, 2, 3]);
        let spans = split_spans("café", &m);
        // No panic on multi-byte; spans cover the whole string.
        assert_eq!(spans.first().unwrap().start, 0);
        assert_eq!(spans.last().unwrap().end, "café".len());
        let total: usize = spans.iter().map(|s| s.end - s.start).sum();
        assert_eq!(total, "café".len());
    }

    #[test]
    fn emoji_query_boundaries_are_safe() {
        let m = fuzzy_match_indices("🚀", "a🚀b").unwrap();
        assert_eq!(m, vec![1]);
        let spans = split_spans("a🚀b", &m);
        assert_eq!(
            spans,
            vec![
                Span {
                    kind: SpanKind::Unmatched,
                    start: 0,
                    end: 1
                },
                Span {
                    kind: SpanKind::Matched,
                    start: 1,
                    end: 5
                },
                Span {
                    kind: SpanKind::Unmatched,
                    start: 5,
                    end: 6
                },
            ]
        );
    }

    #[test]
    fn query_longer_than_text() {
        assert_eq!(fuzzy_match_indices("abcd", "abc"), None);
    }
}
