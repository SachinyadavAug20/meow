//! LCS-based line diff implementation.
//!
//! Converts a pair of same-position diff lines (`-` / `+`) into an edit script
//! and then into [`crate::diff::DiffSegment`]s. Kept in a separate module so
//! [`crate::diff::mod`] stays under the file-size cap.

use crate::diff::{DiffSegment, DiffSegmentKind, LineDiff};

/// Max characters per line before bailing to flat tinting (perf guard).
///
/// Keeps the O(m*n) LCS table bounded: at this cap the table is ~8 MB.
pub(crate) const MAX_LINE_CHARS: usize = 1000;

/// Edit operation produced by the LCS diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    Equal,   // one matched char (old and new both advance)
    Removed, // one old char dropped
    Added,   // one new char added
}

/// Classic LCS-based diff over `char` vectors. Produces an edit script from
/// `old` to `new`. Bounded by input size (see `MAX_LINE_CHARS`).
pub(crate) fn lcs_diff(old: &[char], new: &[char]) -> Vec<Op> {
    let m = old.len();
    let n = new.len();
    // dp[i][j] = LCS length of old[i..] and new[j..].
    let mut dp: Vec<Vec<usize>> = vec![vec![0; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            if old[i] == new[j] {
                dp[i][j] = 1 + dp[i + 1][j + 1];
            } else {
                dp[i][j] = dp[i + 1][j].max(dp[i][j + 1]);
            }
        }
    }
    let mut ops = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < m || j < n {
        if i < m && j < n && old[i] == new[j] && dp[i][j] == 1 + dp[i + 1][j + 1] {
            ops.push(Op::Equal);
            i += 1;
            j += 1;
        } else if j < n && dp[i][j] == dp[i][j + 1] {
            ops.push(Op::Added);
            j += 1;
        } else {
            ops.push(Op::Removed);
            i += 1;
        }
    }
    ops
}

/// Convert edit ops into `DiffSegment`s, merging adjacent equal-kind segments.
pub(crate) fn segments_from_ops(old: &str, new: &str, ops: &[Op]) -> LineDiff {
    let mut segments: Vec<DiffSegment> = Vec::new();
    let mut old_i = 0usize; // char index into old
    let mut new_j = 0usize; // char index into new
    let mut old_byte = 0usize; // byte offset into old
    let mut new_byte = 0usize; // byte offset into new

    for op in ops {
        match op {
            Op::Equal => {
                let ch = old.chars().nth(old_i).unwrap();
                let text = old[old_byte..old_byte + ch.len_utf8()].to_string();
                push(
                    &mut segments,
                    DiffSegmentKind::Equal,
                    Some((old_byte, old_byte + ch.len_utf8())),
                    Some((new_byte, new_byte + ch.len_utf8())),
                    text,
                );
                old_i += 1;
                new_j += 1;
                old_byte += ch.len_utf8();
                new_byte += ch.len_utf8();
            }
            Op::Removed => {
                let ch = old.chars().nth(old_i).unwrap();
                let text = old[old_byte..old_byte + ch.len_utf8()].to_string();
                push(
                    &mut segments,
                    DiffSegmentKind::Removed,
                    Some((old_byte, old_byte + ch.len_utf8())),
                    None,
                    text,
                );
                old_i += 1;
                old_byte += ch.len_utf8();
            }
            Op::Added => {
                let ch = new.chars().nth(new_j).unwrap();
                let text = new[new_byte..new_byte + ch.len_utf8()].to_string();
                push(
                    &mut segments,
                    DiffSegmentKind::Added,
                    None,
                    Some((new_byte, new_byte + ch.len_utf8())),
                    text,
                );
                new_j += 1;
                new_byte += ch.len_utf8();
            }
        }
    }
    LineDiff { segments }
}

fn push(
    segments: &mut Vec<DiffSegment>,
    kind: DiffSegmentKind,
    old_range: Option<(usize, usize)>,
    new_range: Option<(usize, usize)>,
    text: String,
) {
    if let Some(last) = segments.last_mut()
        && last.kind == kind
    {
        last.text.push_str(&text);
        match (last.old_range, old_range) {
            (Some((a, b)), Some((c, d))) if c == b => last.old_range = Some((a, d)),
            _ => {}
        }
        match (last.new_range, new_range) {
            (Some((a, b)), Some((c, d))) if c == b => last.new_range = Some((a, d)),
            _ => {}
        }
    } else {
        segments.push(DiffSegment {
            kind,
            old_range,
            new_range,
            text,
        });
    }
}
