//! Pure-Rust line manipulation operations for `meow-core`.
//!
//! All functions operate on `&[String]` (document lines) and return updated
//! vectors plus adjusted range indices. Zero dependencies — no `gpui`, no
//! `ropey`. These are the pure logic layer; `meow-ui` applies them to the
//! active buffer as a single undoable edit.

/// Move lines `start..=end` up by one line.
///
/// Returns `None` if `start == 0` (already at top). Otherwise returns
/// `(updated_lines, new_start, new_end)` where both indices are decremented by
/// 1 so the selection follows the moved block.
pub fn move_lines_up(
    lines: &[String],
    start: usize,
    end: usize,
) -> Option<(Vec<String>, usize, usize)> {
    if start == 0 || end >= lines.len() || start > end {
        return None;
    }
    let mut out: Vec<String> = lines.to_vec();
    let displaced = out[start - 1].clone();
    // Shift lines[start..=end] left by 1 into positions start-1..=end-1.
    for i in start..=end {
        out[i - 1] = out[i].clone();
    }
    // Place displaced line at end.
    out[end] = displaced;
    let new_start = start.saturating_sub(1);
    let new_end = end.saturating_sub(1);
    Some((out, new_start, new_end))
}

/// Move lines `start..=end` down by one line.
///
/// Returns `None` if `end + 1 >= lines.len()` (already at bottom).
/// Otherwise returns `(updated_lines, new_start, new_end)` where both indices
/// are incremented by 1 so the selection follows the moved block.
pub fn move_lines_down(
    lines: &[String],
    start: usize,
    end: usize,
) -> Option<(Vec<String>, usize, usize)> {
    if end + 1 >= lines.len() || start > end {
        return None;
    }
    let mut out: Vec<String> = lines.to_vec();
    let displaced = out[end + 1].clone();
    // Shift lines[start..=end] right by 1 into positions start+1..=end+1.
    for i in (start..=end).rev() {
        out[i + 1] = out[i].clone();
    }
    // Place displaced line at start.
    out[start] = displaced;
    let new_start = start + 1;
    let new_end = end + 1;
    Some((out, new_start, new_end))
}

/// Duplicate lines `start..=end`, inserting a copy immediately after `end`.
///
/// Returns `(updated_lines, new_start, new_end)` where the new range covers
/// the duplicated block: `new_start = end + 1`, `new_end = end + 1 + (end - start)`.
pub fn duplicate_lines(lines: &[String], start: usize, end: usize) -> (Vec<String>, usize, usize) {
    if lines.is_empty() || start > end || end >= lines.len() {
        return (lines.to_vec(), start, end);
    }
    let mut out: Vec<String> = lines.to_vec();
    let block: Vec<String> = lines[start..=end].to_vec();
    let insert_at = end + 1;
    out.splice(insert_at..insert_at, block.iter().cloned());
    let block_len = end - start + 1;
    let new_start = insert_at;
    let new_end = insert_at + block_len - 1;
    (out, new_start, new_end)
}

/// Sort lines `start..=end` lexicographically (by Unicode scalar value).
///
/// Returns a new `Vec<String>` with the range sorted in place.
pub fn sort_lines(lines: &[String], start: usize, end: usize) -> Vec<String> {
    if lines.is_empty() || start > end || end >= lines.len() {
        return lines.to_vec();
    }
    let mut out: Vec<String> = lines.to_vec();
    out[start..=end].sort();
    out
}

/// Sort lines `start..=end` in reverse lexicographic order.
pub fn sort_lines_descending(lines: &[String], start: usize, end: usize) -> Vec<String> {
    if lines.is_empty() || start > end || end >= lines.len() {
        return lines.to_vec();
    }
    let mut out: Vec<String> = lines.to_vec();
    out[start..=end].sort_by(|a, b| b.cmp(a));
    out
}

/// Trim trailing whitespace from every line in `start..=end`.
///
/// Returns a new `Vec<String>` with the range trimmed. Lines with no trailing
/// whitespace are unchanged.
pub fn trim_trailing_whitespace_lines(lines: &[String], start: usize, end: usize) -> Vec<String> {
    if lines.is_empty() || start > end || end >= lines.len() {
        return lines.to_vec();
    }
    let mut out: Vec<String> = lines.to_vec();
    for line in out.iter_mut().take(end + 1).skip(start) {
        *line = line.trim_end_matches([' ', '\t']).to_string();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_lines_up_single_line_not_at_top() {
        let lines = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let (out, new_start, new_end) = move_lines_up(&lines, 1, 1).unwrap();
        assert_eq!(out, vec!["b", "a", "c"]);
        assert_eq!((new_start, new_end), (0, 0));
    }

    #[test]
    fn move_lines_up_range() {
        let lines = vec![
            "1".to_string(),
            "2".to_string(),
            "3".to_string(),
            "4".to_string(),
        ];
        let (out, new_start, new_end) = move_lines_up(&lines, 1, 2).unwrap();
        assert_eq!(out, vec!["2", "3", "1", "4"]);
        assert_eq!((new_start, new_end), (0, 1));
    }

    #[test]
    fn move_lines_up_at_top_returns_none() {
        let lines = vec!["a".to_string(), "b".to_string()];
        assert!(move_lines_up(&lines, 0, 0).is_none());
    }

    #[test]
    fn move_lines_down_single_line_not_at_bottom() {
        let lines = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let (out, new_start, new_end) = move_lines_down(&lines, 0, 0).unwrap();
        assert_eq!(out, vec!["b", "a", "c"]);
        assert_eq!((new_start, new_end), (1, 1));
    }

    #[test]
    fn move_lines_down_range() {
        let lines = vec![
            "1".to_string(),
            "2".to_string(),
            "3".to_string(),
            "4".to_string(),
        ];
        let (out, new_start, new_end) = move_lines_down(&lines, 1, 2).unwrap();
        assert_eq!(out, vec!["1", "4", "2", "3"]);
        assert_eq!((new_start, new_end), (2, 3));
    }

    #[test]
    fn move_lines_down_at_bottom_returns_none() {
        let lines = vec!["a".to_string(), "b".to_string()];
        assert!(move_lines_down(&lines, 1, 1).is_none());
    }

    #[test]
    fn duplicate_lines_single() {
        let lines = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let (out, new_start, new_end) = duplicate_lines(&lines, 0, 0);
        assert_eq!(out, vec!["a", "a", "b", "c"]);
        assert_eq!((new_start, new_end), (1, 1));
    }

    #[test]
    fn duplicate_lines_range() {
        let lines = vec!["1".to_string(), "2".to_string(), "3".to_string()];
        let (out, new_start, new_end) = duplicate_lines(&lines, 0, 1);
        assert_eq!(out, vec!["1", "2", "1", "2", "3"]);
        assert_eq!((new_start, new_end), (2, 3));
    }

    #[test]
    fn sort_lines_range() {
        let lines = vec![
            "banana".to_string(),
            "Apple".to_string(),
            "cherry".to_string(),
        ];
        let out = sort_lines(&lines, 0, 2);
        assert_eq!(out, vec!["Apple", "banana", "cherry"]);
    }

    #[test]
    fn sort_lines_partial_range() {
        let lines = vec![
            "z".to_string(),
            "c".to_string(),
            "a".to_string(),
            "b".to_string(),
        ];
        let out = sort_lines(&lines, 1, 2);
        assert_eq!(out, vec!["z", "a", "c", "b"]);
    }

    #[test]
    fn move_lines_up_invalid_range_returns_none() {
        let lines = vec!["a".to_string(), "b".to_string()];
        assert!(move_lines_up(&lines, 1, 0).is_none()); // start > end
        assert!(move_lines_up(&lines, 5, 5).is_none()); // out of bounds
    }

    #[test]
    fn move_lines_down_invalid_range_returns_none() {
        let lines = vec!["a".to_string(), "b".to_string()];
        assert!(move_lines_down(&lines, 1, 0).is_none());
        assert!(move_lines_down(&lines, 5, 5).is_none());
    }

    #[test]
    fn sort_lines_descending_range() {
        let lines = vec![
            "a".to_string(),
            "c".to_string(),
            "b".to_string(),
            "d".to_string(),
        ];
        let out = sort_lines_descending(&lines, 0, 3);
        assert_eq!(out, vec!["d", "c", "b", "a"]);
    }

    #[test]
    fn trim_trailing_whitespace_lines_trims() {
        let lines = vec!["a  \t".to_string(), "b".to_string(), "c   ".to_string()];
        let out = trim_trailing_whitespace_lines(&lines, 0, 2);
        assert_eq!(out, vec!["a".to_string(), "b".to_string(), "c".to_string()]);
    }

    #[test]
    fn trim_trailing_whitespace_lines_untouched_when_clean() {
        let lines = vec!["a".to_string(), "b".to_string()];
        let out = trim_trailing_whitespace_lines(&lines, 0, 1);
        assert_eq!(out, vec!["a".to_string(), "b".to_string()]);
    }
}
