//! Visible-occurrence scanning for word-under-cursor highlighting.
//! Extracted from `word_occurrences.rs` to keep that file under the LOC cap.

/// Scan the visible viewport slice `lines` for exact whole-word matches of
/// `word`, returning `(rel_line_idx, start_char_col, end_char_col)` for each
/// match, capped at `max_matches`.
///
/// A match counts only when the characters immediately before and after the
/// match are **not** identifier characters (`is_alphanumeric` or `_`), so
/// `foo` does not match inside `foobar`, `my_foo`, or `foo1`. Matches at the
/// very start or end of a line automatically satisfy the boundary check.
///
/// `lines` is the visible viewport slice (one `&str` per logical line), and
/// `rel_line_idx` is the index into that slice (not an absolute buffer line).
pub fn find_visible_occurrences(
    lines: &[&str],
    word: &str,
    max_matches: usize,
) -> Vec<(usize, usize, usize)> {
    if word.is_empty() || max_matches == 0 {
        return Vec::new();
    }
    let word_char_count = word.chars().count();
    let mut out: Vec<(usize, usize, usize)> = Vec::new();
    for (rel_idx, line) in lines.iter().enumerate() {
        if out.len() >= max_matches {
            break;
        }
        let mut search_from = 0;
        while out.len() < max_matches {
            let Some(byte_start) = line[search_from..].find(word) else {
                break;
            };
            let byte_start = byte_start + search_from;
            let byte_end = byte_start + word.len();
            // Whole-word boundary: char before start and char after end must
            // not be identifier characters.
            let left_ok =
                byte_start == 0 || !is_id_char(line[..byte_start].chars().next_back().unwrap());
            let right_ok =
                byte_end >= line.len() || !is_id_char(line[byte_end..].chars().next().unwrap());
            if left_ok && right_ok {
                // Return true char columns.
                let start_char = line[..byte_start].chars().count();
                out.push((rel_idx, start_char, start_char + word_char_count));
            }
            search_from = byte_end;
        }
    }
    out
}

fn is_id_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Multi-byte (emoji / CJK) text must not panic when sliced at byte
    /// offsets — the scanner indexes into `line` at `find()` results, which are
    /// always valid char boundaries, but the regression test locks that in.
    #[test]
    fn find_visible_occurrences_multibyte_does_not_panic() {
        // "🙂" = 4 bytes, "αβγ" = 6 bytes, "日本語" = 9 bytes. Byte offsets from
        // `find()` are valid char boundaries; char columns count Unicode chars.
        let lines = ["🙂foo🙂 bar", "foo baz", "αβγ foo αβγ", "日本語 foo 日本語"];
        let found = find_visible_occurrences(&lines, "foo", 10);
        assert_eq!(found, vec![(0, 1, 4), (1, 0, 3), (2, 4, 7), (3, 4, 7)]);
    }

    #[test]
    fn find_visible_occurrences_respects_word_boundaries_multibyte() {
        // "foo" inside "foobar" (adjacent to multibyte) must not match.
        let lines = ["foobar🙂", "🙂foobar", "foo🙂bar"];
        assert_eq!(find_visible_occurrences(&lines, "foo", 10), vec![(2, 0, 3)]);
    }

    #[test]
    fn find_visible_occurrences_empty_and_capped() {
        let lines = ["foo foo foo foo"];
        assert_eq!(find_visible_occurrences(&lines, "", 10).len(), 0);
        assert_eq!(find_visible_occurrences(&lines, "foo", 0).len(), 0);
        assert_eq!(find_visible_occurrences(&lines, "foo", 2).len(), 2);
    }
}
