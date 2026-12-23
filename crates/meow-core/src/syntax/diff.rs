//! Native unified-diff syntax highlighter for `.diff` / `.patch` files.
//!
//! Tokenizes a single line of unified-diff output into spans:
//!
//! - `diff --git ...` / `index ...` → `TokenKind::Keyword`
//! - `--- a/...` / `+++ b/...` → `TokenKind::Heading`
//! - `@@ -a,b +c,d @@ ...` hunk header → `TokenKind::Type`, with the trailing
//!   context function name (if any) in `TokenKind::Comment`
//! - `+` added lines (not `+++`) → `TokenKind::String`
//! - `-` deleted lines (not `---`) → `TokenKind::Operator`
//! - Context lines (starting with ` `) → plain `TokenKind::Plain`
//! - Everything else (e.g. `Binary files ... differ`) → `TokenKind::Plain`

use crate::syntax::{HighlightSpan, TokenKind, push};

/// Highlight one line of unified-diff text.
pub fn highlight(line: &str) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();

    // `diff --git a/... b/...`
    if line.starts_with("diff --git ") {
        push(&mut spans, 0, 11, TokenKind::Keyword); // "diff --git"
        return spans;
    }

    // `index <hash>..<hash> <mode>`
    if line.starts_with("index ") {
        push(&mut spans, 0, 6, TokenKind::Keyword); // "index"
        return spans;
    }

    // `--- a/...` / `+++ b/...`
    if line.starts_with("--- ") {
        push(&mut spans, 0, 4, TokenKind::Heading); // "---"
        return spans;
    }
    if line.starts_with("+++ ") {
        push(&mut spans, 0, 4, TokenKind::Heading); // "+++"
        return spans;
    }

    // `@@ -a[,b] +c[,d] @@ [context]`
    if line.starts_with("@@") {
        // Find the closing `@@` of the hunk header.
        let mut close_at = None;
        let mut i = 2;
        while i + 1 < line.len() {
            if line.as_bytes()[i] == b'@' && line.as_bytes()[i + 1] == b'@' {
                close_at = Some(i);
                break;
            }
            i += 1;
        }
        match close_at {
            Some(close) => {
                // Type covers "@@ ... @@"
                push(&mut spans, 0, close + 2, TokenKind::Type);
                // Context after the closing `@@`, if any.
                let rest = line[close + 2..].trim_start();
                if !rest.is_empty() {
                    let start = line.len() - rest.len();
                    push(&mut spans, start, line.len(), TokenKind::Comment);
                }
            }
            None => {
                push(&mut spans, 0, line.len(), TokenKind::Type);
            }
        }
        return spans;
    }

    // Added line: `+` but not `+++`
    if let Some(rest) = line.strip_prefix('+')
        && !rest.starts_with("++")
    {
        push(&mut spans, 0, 1, TokenKind::String); // "+"
        if !rest.is_empty() {
            push(&mut spans, 1, line.len(), TokenKind::String);
        }
        return spans;
    }

    // Deleted line: `-` but not `---`
    if let Some(rest) = line.strip_prefix('-')
        && !rest.starts_with("--")
    {
        push(&mut spans, 0, 1, TokenKind::Operator); // "-"
        if !rest.is_empty() {
            push(&mut spans, 1, line.len(), TokenKind::Constant);
        }
        return spans;
    }

    // Context line (starts with a space) or anything else: plain.
    push(&mut spans, 0, line.len(), TokenKind::Plain);
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span_kinds(line: &str) -> Vec<(usize, usize, TokenKind)> {
        highlight(line)
            .into_iter()
            .map(|s| (s.start_byte, s.end_byte, s.kind))
            .collect()
    }

    #[test]
    fn diff_git_header() {
        let spans = span_kinds("diff --git a/src/main.rs b/src/main.rs");
        assert_eq!(spans, vec![(0, 11, TokenKind::Keyword)]);
    }

    #[test]
    fn index_header() {
        let spans = span_kinds("index a1b2c3d..e4f5g6h 100644");
        assert_eq!(spans, vec![(0, 6, TokenKind::Keyword)]);
    }

    #[test]
    fn minus_plus_headers() {
        let spans = span_kinds("--- a/src/main.rs");
        assert_eq!(spans, vec![(0, 4, TokenKind::Heading)]);
        let spans = span_kinds("+++ b/src/main.rs");
        assert_eq!(spans, vec![(0, 4, TokenKind::Heading)]);
    }

    #[test]
    fn hunk_header_with_context() {
        let spans = span_kinds("@@ -1,3 +1,4 @@ fn main() {");
        assert_eq!(spans[0], (0, 15, TokenKind::Type)); // "@@ -1,3 +1,4 @@"
        assert_eq!(spans[1], (16, 27, TokenKind::Comment)); // "fn main() {"
    }

    #[test]
    fn hunk_header_without_context() {
        let spans = span_kinds("@@ -1 +1 @@");
        assert_eq!(spans, vec![(0, 11, TokenKind::Type)]);
    }

    #[test]
    fn added_line() {
        let spans = span_kinds("+let x = 1;");
        assert_eq!(
            spans,
            vec![(0, 1, TokenKind::String), (1, 11, TokenKind::String)]
        );
    }

    #[test]
    fn added_line_not_triple_plus() {
        // `+++ b/file` is a header, not an added line.
        let spans = span_kinds("+++ b/src/main.rs");
        assert_eq!(spans, vec![(0, 4, TokenKind::Heading)]);
    }

    #[test]
    fn removed_line() {
        let spans = span_kinds("-let y = 2;");
        assert_eq!(
            spans,
            vec![(0, 1, TokenKind::Operator), (1, 11, TokenKind::Constant)]
        );
    }

    #[test]
    fn removed_line_not_triple_minus() {
        let spans = span_kinds("--- a/src/main.rs");
        assert_eq!(spans, vec![(0, 4, TokenKind::Heading)]);
    }

    #[test]
    fn context_line() {
        let spans = span_kinds(" fn main() {");
        assert_eq!(spans, vec![(0, 12, TokenKind::Plain)]);
    }

    #[test]
    fn binary_line_plain() {
        let spans = span_kinds("Binary files a/out and b/out differ");
        assert_eq!(spans, vec![(0, 35, TokenKind::Plain)]);
    }

    #[test]
    fn empty_line() {
        let spans = span_kinds("");
        assert!(spans.is_empty());
    }
}
