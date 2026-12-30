//! Pure word-level (character-level) diff engine.
//!
//! Compares a paired `-` / `+` diff line at intra-line granularity and emits a
//! sequence of segments (`equal` / `removed` / `added`) so the UI can tint only
//! the changed tokens instead of highlighting the whole line flatly.
//!
//! Zero `gpui`/`tokio` deps — pure string logic, unit-testable, and bounded so
//! pathological long lines never stall.

/// Kind of a diff segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffSegmentKind {
    /// Text common to both lines (shown in both columns, un-tinted).
    Equal,
    /// Text present only in the old (`-`) line (removed, red tint).
    Removed,
    /// Text present only in the new (`+`) line (added, green tint).
    Added,
}

/// One segment of a word-level line diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffSegment {
    pub kind: DiffSegmentKind,
    /// Slice of the old line this segment covers (`None` for pure-`added`).
    pub old_range: Option<(usize, usize)>,
    /// Slice of the new line this segment covers (`None` for pure-`removed`).
    pub new_range: Option<(usize, usize)>,
    /// Display text (old text for removed/equal, new text for added/equal).
    pub text: String,
}

/// Result of diffing one old line against one new line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineDiff {
    pub segments: Vec<DiffSegment>,
}

/// Character-level diff of two same-position lines (`-` line vs `+` line).
///
/// Returns `None` when either line is empty (caller falls back to flat line
/// tinting) or when the lines exceed `MAX_LINE_CHARS` (callee falls back to
/// flat tinting to avoid stalling on minified/generated lines).
///
/// UTF-8 safe: operates on `char` boundaries and re-slices by `char.len()`.
pub fn word_level_diff(old: &str, new: &str) -> Option<LineDiff> {
    if old.is_empty() || new.is_empty() {
        return None;
    }
    let old_chars: Vec<char> = old.chars().collect();
    let new_chars: Vec<char> = new.chars().collect();
    if old_chars.len() > lcs::MAX_LINE_CHARS || new_chars.len() > lcs::MAX_LINE_CHARS {
        return None;
    }
    let ops = lcs::lcs_diff(&old_chars, &new_chars);
    Some(lcs::segments_from_ops(old, new, &ops))
}

/// LCS-based line diff implementation (in a separate file to stay under the
/// file-size cap).
pub(crate) mod lcs;

/// Pure unified-diff hunk splitter for side-by-side (split) rendering.
pub mod split;

#[cfg(test)]
mod tests {
    use super::*;

    fn text(seg: &DiffSegment) -> &str {
        &seg.text
    }

    #[test]
    fn identical_lines_produce_only_equal() {
        let d = word_level_diff("hello world", "hello world").unwrap();
        assert_eq!(d.segments.len(), 1);
        assert_eq!(d.segments[0].kind, DiffSegmentKind::Equal);
        assert_eq!(text(&d.segments[0]), "hello world");
    }

    #[test]
    fn insertion_is_added() {
        let d = word_level_diff("let x = 1;", "let x = 2;").unwrap();
        let added: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Added)
            .map(text)
            .collect();
        let removed: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Removed)
            .map(text)
            .collect();
        assert_eq!(added, vec!["2"]);
        assert_eq!(removed, vec!["1"]);
    }

    #[test]
    fn deletion_is_removed() {
        let d = word_level_diff("let x = 1;", "let x = ;").unwrap();
        let removed: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Removed)
            .map(text)
            .collect();
        assert_eq!(removed, vec!["1"]);
    }

    #[test]
    fn replacement_is_removed_then_added() {
        let d = word_level_diff("abc", "xyz").unwrap();
        let added: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Added)
            .map(text)
            .collect();
        let removed: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Removed)
            .map(text)
            .collect();
        assert_eq!(added, vec!["xyz"]);
        assert_eq!(removed, vec!["abc"]);
    }

    #[test]
    fn empty_old_returns_none() {
        assert!(word_level_diff("", "abc").is_none());
    }

    #[test]
    fn empty_new_returns_none() {
        assert!(word_level_diff("abc", "").is_none());
    }

    #[test]
    fn utf8_char_boundary_safe() {
        let d = word_level_diff("héllo", "hëllo").unwrap();
        let added: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Added)
            .map(text)
            .collect();
        let removed: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Removed)
            .map(text)
            .collect();
        let equal: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Equal)
            .map(text)
            .collect();
        assert_eq!(added, vec!["ë"]);
        assert_eq!(removed, vec!["é"]);
        assert_eq!(equal, vec!["h", "llo"]);
    }

    #[test]
    fn long_line_bails_to_none() {
        let long = "x".repeat(lcs::MAX_LINE_CHARS + 1);
        assert!(word_level_diff(&long, &long).is_none());
    }

    #[test]
    fn multi_word_change() {
        let d = word_level_diff("foo bar baz", "foo qux baz").unwrap();
        let added: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Added)
            .map(text)
            .collect();
        let removed: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Removed)
            .map(text)
            .collect();
        assert_eq!(added, vec!["qux"]);
        assert_eq!(removed, vec!["bar"]);
    }
}
