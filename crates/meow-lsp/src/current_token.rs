//! Current-token extraction for local completion.
//! Extracted from `local_complete.rs` to keep that file under the LOC cap.

/// Current identifier token at `char_col` within a single `line`.
///
/// Returns the maximal run of identifier characters containing or adjacent to
/// `char_col`. Non-identifier characters (including multi-byte UTF-8 like `→`
/// or `₹`) act as token boundaries.
pub(crate) fn current_token_in_line(line: &str, char_col: usize) -> String {
    let mut col = char_col.min(line.chars().count());
    while col > 0 {
        let ch = line.chars().nth(col - 1).unwrap();
        if ch.is_alphanumeric() || ch == '_' {
            col -= 1;
        } else {
            break;
        }
    }
    let mut end = col;
    let char_count = line.chars().count();
    while end < char_count {
        let ch = line.chars().nth(end).unwrap();
        if ch.is_alphanumeric() || ch == '_' {
            end += 1;
        } else {
            break;
        }
    }
    line.chars().skip(col).take(end - col).collect()
}
