//! Pure unified-diff hunk splitter for side-by-side (split) diff rendering.
//!
//! Aligns the change lines of one or more unified diff hunks into paired
//! rows of `(Option<OldLine>, Option<NewLine>)` suitable for a two-column
//! "old | new" view. Zero dependencies — pure string logic, unit-testable,
//! and bounded so pathological diffs never stall.

/// One side-by-side diff row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitRow {
    /// Old (`-`) side content, `None` for a pure addition.
    pub old: Option<String>,
    /// New (`+`) side content, `None` for a pure deletion.
    pub new: Option<String>,
    /// Whether this row pairs a removal with an addition (an intra-line
    /// modification) versus a pure insert/delete/context row.
    pub paired_modify: bool,
}

/// Classification of a single unified-diff content line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Context, // ` line` — present in both files
    Remove,  // `-line` — present only in the old file
    Add,     // `+line` — present only in the new file
}

/// Split a unified diff body into side-by-side rows.
///
/// `lines` are the content lines of a unified diff **without** the `@@`
/// hunk headers or `---`/`+++` file headers (each line already stripped of
/// its leading ` ` / `-` / `+` prefix, with `kind` supplied separately).
///
/// Adjacent `-`/`+` pairs are merged into a single paired-modify row so a
/// changed line renders side-by-side instead of as a delete above an insert.
/// Pure insertions and deletions each get their own row with `None` on the
/// absent side. Context lines appear in both columns.
pub fn align_split_rows(lines: &[(LineKind, &str)]) -> Vec<SplitRow> {
    let mut rows: Vec<SplitRow> = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        match lines[i].0 {
            LineKind::Context => {
                rows.push(SplitRow {
                    old: Some(lines[i].1.to_string()),
                    new: Some(lines[i].1.to_string()),
                    paired_modify: false,
                });
                i += 1;
            }
            LineKind::Remove => {
                // Pair a removal with the immediately following addition (modify).
                if i + 1 < lines.len() && lines[i + 1].0 == LineKind::Add {
                    rows.push(SplitRow {
                        old: Some(lines[i].1.to_string()),
                        new: Some(lines[i + 1].1.to_string()),
                        paired_modify: true,
                    });
                    i += 2;
                } else {
                    rows.push(SplitRow {
                        old: Some(lines[i].1.to_string()),
                        new: None,
                        paired_modify: false,
                    });
                    i += 1;
                }
            }
            LineKind::Add => {
                rows.push(SplitRow {
                    old: None,
                    new: Some(lines[i].1.to_string()),
                    paired_modify: false,
                });
                i += 1;
            }
        }
    }
    rows
}

/// Diff a paired modify row's old/new text at intra-line granularity, returning
/// the word-level segments so the UI can tint only changed tokens.
///
/// Returns `None` when either side is empty or the lines are identical (no
/// highlighting needed) or when the lines exceed `MAX_LINE_CHARS`.
pub fn word_diff_pair(old: &str, new: &str) -> Option<crate::diff::LineDiff> {
    if old == new {
        return None;
    }
    crate::diff::word_level_diff(old, new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::DiffSegmentKind;

    #[test]
    fn pure_insert_gets_own_row() {
        let lines = [(LineKind::Add, "let x = 1;")];
        let rows = align_split_rows(&lines);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].old, None);
        assert_eq!(rows[0].new, Some("let x = 1;".to_string()));
        assert!(!rows[0].paired_modify);
    }

    #[test]
    fn pure_delete_gets_own_row() {
        let lines = [(LineKind::Remove, "let x = 0;")];
        let rows = align_split_rows(&lines);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].old, Some("let x = 0;".to_string()));
        assert_eq!(rows[0].new, None);
    }

    #[test]
    fn adjacent_remove_add_pair_into_modify_row() {
        let lines = [
            (LineKind::Remove, "let x = 0;"),
            (LineKind::Add, "let x = 1;"),
        ];
        let rows = align_split_rows(&lines);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].old, Some("let x = 0;".to_string()));
        assert_eq!(rows[0].new, Some("let x = 1;".to_string()));
        assert!(rows[0].paired_modify);
    }

    #[test]
    fn context_appears_in_both_columns() {
        let lines = [(LineKind::Context, "fn foo() {")];
        let rows = align_split_rows(&lines);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].old, Some("fn foo() {".to_string()));
        assert_eq!(rows[0].new, Some("fn foo() {".to_string()));
    }

    #[test]
    fn multi_hunk_sequence_preserves_order() {
        let lines = [
            (LineKind::Remove, "old one"),
            (LineKind::Add, "new one"),
            (LineKind::Context, "shared"),
            (LineKind::Add, "added only"),
            (LineKind::Remove, "deleted only"),
        ];
        let rows = align_split_rows(&lines);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].paired_modify);
        assert_eq!(rows[1].old, Some("shared".to_string()));
        assert_eq!(rows[1].new, Some("shared".to_string()));
        assert_eq!(rows[2].old, None);
        assert_eq!(rows[2].new, Some("added only".to_string()));
        assert_eq!(rows[3].old, Some("deleted only".to_string()));
        assert_eq!(rows[3].new, None);
    }

    #[test]
    fn empty_input_yields_no_rows() {
        assert!(align_split_rows(&[]).is_empty());
    }

    #[test]
    fn identical_pair_returns_no_word_diff() {
        assert!(word_diff_pair("hello", "hello").is_none());
    }

    #[test]
    fn differing_pair_produces_segments() {
        let d = word_diff_pair("let x = 1;", "let x = 2;").unwrap();
        let added: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Added)
            .map(|s| s.text.as_str())
            .collect();
        let removed: Vec<&str> = d
            .segments
            .iter()
            .filter(|s| s.kind == DiffSegmentKind::Removed)
            .map(|s| s.text.as_str())
            .collect();
        assert_eq!(added, vec!["2"]);
        assert_eq!(removed, vec!["1"]);
    }

    #[test]
    fn empty_side_returns_none() {
        assert!(word_diff_pair("", "abc").is_none());
        assert!(word_diff_pair("abc", "").is_none());
    }
}
