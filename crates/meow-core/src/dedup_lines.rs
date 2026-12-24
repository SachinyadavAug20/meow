//! Line deduplication: remove duplicate lines while preserving
//! first-occurrence order and original line endings (`\n` vs `\r\n`).

/// Remove duplicate lines from `text`, preserving first-occurrence order and
/// the original line ending (`\n` vs `\r\n`) of each kept line.
///
/// The line *content* (without its line ending) is compared for dedup, so
/// `"a\n"` and `"a\r\n"` count as the same logical line and the first-seen
/// ending wins. Each kept line is emitted as `content + ending`, so a trailing
/// newline on a kept line is preserved and a dropped duplicate's ending is
/// dropped with it.
pub fn deduplicate_lines(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let ends_with_newline = text.ends_with('\n');

    // Split into `(content, ending)` pairs, one per `\n`-terminated line plus
    // a final unterminated fragment (if any).
    let mut parts: Vec<(&str, &str)> = Vec::new();
    let mut remaining = text;
    while let Some(idx) = remaining.find('\n') {
        let piece = &remaining[..idx];
        let (content, ending) = piece
            .strip_suffix('\r')
            .map(|s| (s, "\r\n"))
            .unwrap_or((piece, "\n"));
        parts.push((content, ending));
        remaining = &remaining[idx + 1..];
    }
    if !remaining.is_empty() {
        parts.push((remaining, ""));
    }

    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut kept: Vec<(&str, &str)> = Vec::new();
    for (content, ending) in parts {
        if seen.insert(content) {
            kept.push((content, ending));
        }
    }

    let mut out = String::with_capacity(text.len());
    let last = kept.len().saturating_sub(1);
    for (i, (content, ending)) in kept.iter().enumerate() {
        out.push_str(content);
        // Emit the line's ending unless it's the last kept line and the input
        // did not end with a newline (avoids introducing a dangling trailing
        // newline when the final input line was dropped as a duplicate).
        if i < last || ends_with_newline {
            out.push_str(ending);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicate_preserves_order_and_first_occurrence() {
        assert_eq!(deduplicate_lines("a\nb\na\nc\nb"), "a\nb\nc");
    }

    #[test]
    fn deduplicate_crlf_preserves_ending() {
        assert_eq!(deduplicate_lines("a\r\nb\r\n"), "a\r\nb\r\n");
    }

    #[test]
    fn deduplicate_mixed_endings_first_wins() {
        assert_eq!(deduplicate_lines("a\nb\r\na\n"), "a\nb\r\n");
    }

    #[test]
    fn deduplicate_empty() {
        assert_eq!(deduplicate_lines(""), "");
    }

    #[test]
    fn deduplicate_single_line() {
        assert_eq!(deduplicate_lines("hello"), "hello");
    }

    #[test]
    fn deduplicate_trailing_newline_preserved() {
        assert_eq!(deduplicate_lines("a\nb\n"), "a\nb\n");
    }

    #[test]
    fn deduplicate_no_trailing_newline() {
        assert_eq!(deduplicate_lines("a\nb"), "a\nb");
    }
}
