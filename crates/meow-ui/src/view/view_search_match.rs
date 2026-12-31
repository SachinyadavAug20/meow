//! Search match info computation — extracted from `view_render.rs` to stay
//! under the 300 LOC cap.

use meow_core::{Buffer, Position};
use meow_engine::workspace_search::{find_from, smart_case};

/// Compute the search match count annotation `[current/total]` for the status
/// bar. Returns `None` when there are no matches.
///
/// Scans the buffer line-by-line via `buf.line_str(i)` instead of cloning the
/// whole file into a `Vec<String>`, so an active search never pays a
/// full-file allocation on every render frame.
pub fn search_match_info(
    buf: &Buffer,
    line_count: usize,
    pattern: &str,
    cursor: Position,
) -> Option<String> {
    // No active search → nothing to annotate. Also guards against an empty
    // pattern, which `find_from` would otherwise match at every offset.
    if pattern.is_empty() {
        return None;
    }
    let case_sensitive = smart_case(pattern);
    let pat_len = pattern.chars().count();
    let mut total = 0usize;
    let mut current_idx = 0usize;
    for line in 0..line_count {
        let line_str = buf.line_str(line).unwrap_or_default();
        let mut start = 0;
        while let Some(col) = find_from(&line_str, pattern, start, case_sensitive) {
            total += 1;
            let end = col + pat_len;
            if current_idx == 0 && line == cursor.line && cursor.col >= col && cursor.col < end {
                current_idx = total;
            }
            start = end;
        }
    }
    if total > 0 && current_idx == 0 {
        current_idx = 1;
    }
    if total > 0 {
        Some(format!(" [{current_idx}/{total}]"))
    } else {
        None
    }
}
