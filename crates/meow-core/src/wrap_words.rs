//! Word-boundary-aware line wrapping.
//!
//! Splits a logical line into visual segments that respect word boundaries,
//! avoiding mid-word breaks when possible.

use crate::wrap::char_to_byte;

/// Split a logical line into visual segments respecting word boundaries.
///
/// Attempts to break at whitespace so words are never split mid-word. Falls
/// back to hard character-limit splitting (`wrap_line`) when a single word is
/// longer than `max_cols` or no whitespace exists within the window.
///
/// - Empty line → `vec![(0, 0)]`.
/// - `max_cols == 0` → the whole line as one segment.
/// - Splits only on safe UTF-8 char boundaries.
pub fn wrap_line_words(line: &str, max_cols: usize) -> Vec<(usize, usize)> {
    let char_count = line.chars().count();
    if char_count == 0 {
        return vec![(0, 0)];
    }
    if max_cols == 0 {
        return vec![(0, char_count)];
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut seg_start = 0usize;
    while seg_start < char_count {
        let hard_end = (seg_start + max_cols).min(char_count);
        if hard_end == char_count {
            // Last segment reaches the end of the line.
            out.push((seg_start, char_count));
            break;
        }
        // Look backward from hard_end for a whitespace boundary within
        // [seg_start, hard_end).
        let mut break_at: Option<usize> = None;
        for (offset, c) in line[char_to_byte(line, seg_start)..char_to_byte(line, hard_end)]
            .char_indices()
            .rev()
        {
            if c.is_whitespace() {
                break_at = Some(seg_start + offset);
                break;
            }
        }
        match break_at {
            Some(ws) => {
                // Break at the whitespace: include the space in this segment,
                // start the next segment after it.
                out.push((seg_start, ws + 1));
                seg_start = ws + 1;
            }
            None => {
                // No whitespace in the window — hard-split at max_cols.
                out.push((seg_start, hard_end));
                seg_start = hard_end;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wrap::wrap_line;

    #[test]
    fn wrap_line_words_breaks_at_spaces() {
        let segs = wrap_line_words("hello world this is a test", 10);
        // "hello " (6), "world " (6), "this is a " (10, exactly max_cols), "test" (4).
        assert_eq!(segs, vec![(0, 6), (6, 12), (12, 22), (22, 26)]);
        // Concatenation reconstructs the original.
        let rebuilt: String = segs
            .iter()
            .map(|(s, e)| {
                let bs = char_to_byte("hello world this is a test", *s);
                let be = char_to_byte("hello world this is a test", *e);
                &"hello world this is a test"[bs..be]
            })
            .collect();
        assert_eq!(rebuilt, "hello world this is a test");
        // No segment exceeds max_cols.
        for (s, e) in &segs {
            assert!(e - s <= 10);
        }
    }

    #[test]
    fn wrap_line_words_long_word_hard_split() {
        // "abcdefghij" is 10 chars, longer than max_cols=5, so hard-split.
        let segs = wrap_line_words("abcdefghij", 5);
        assert_eq!(segs, vec![(0, 5), (5, 10)]);
    }

    #[test]
    fn wrap_line_words_no_spaces_hard_split() {
        let segs = wrap_line_words("abcdefghij", 3);
        assert_eq!(segs, vec![(0, 3), (3, 6), (6, 9), (9, 10)]);
    }

    #[test]
    fn wrap_line_words_empty() {
        assert_eq!(wrap_line_words("", 10), vec![(0, 0)]);
    }

    #[test]
    fn wrap_line_words_max_cols_zero() {
        assert_eq!(wrap_line_words("hello world", 0), vec![(0, 11)]);
    }

    #[test]
    fn wrap_line_words_fits_one_segment() {
        let segs = wrap_line_words("hello world", 100);
        assert_eq!(segs, vec![(0, 11)]);
    }

    #[test]
    fn wrap_line_words_matches_wrap_for_single_word() {
        // A single word with no spaces behaves the same as wrap_line.
        let words = wrap_line_words("hello", 3);
        let hard = wrap_line("hello", 3);
        assert_eq!(words, hard);
    }
}
