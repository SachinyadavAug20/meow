//! Language-aware line-comment engine.
//!
//! Pure `meow-core` logic for toggling line comments (`gcc`, `gc`, `Ctrl+/`).
//! Zero `gpui` / UI. The comment prefix table mirrors
//! [`crate::comment::comment_prefix`] but always returns a usable prefix
//! (`"//"` fallback) so callers never have to handle `None`.

use crate::Language;
use crate::comment::comment_prefix;

/// Line-comment prefix for `language`. Returns `"//"` for languages without a
/// dedicated line comment (Plain Text, Markdown, …) so callers always have a
/// usable prefix.
pub fn line_comment_prefix(language: Language) -> &'static str {
    comment_prefix(language).unwrap_or("//")
}

/// Return the leading-whitespace byte offset of `line` (number of leading
/// whitespace bytes before the first non-whitespace char), or `line.len()`
/// when blank. This is a byte offset, safe for slicing `&str`.
fn leading_ws(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Toggle line comments on `lines[start_line..=end_line]`.
///
/// Returns a vector of `(line_index, new_line_text)` for every non-blank line
/// that changed. Blank lines are left untouched.
///
/// - If every non-blank line in the range already starts (after leading
///   whitespace) with the comment prefix, the prefix (plus at most one
///   following space) is removed — i.e. uncomment.
/// - Otherwise the prefix + a space is inserted at the minimum leading
///   whitespace column across the non-blank lines — i.e. comment.
pub fn toggle_lines_comment(
    lines: &[String],
    start_line: usize,
    end_line: usize,
    language: Language,
) -> Vec<(usize, String)> {
    let prefix = line_comment_prefix(language);
    let mut non_blank: Vec<usize> = Vec::new();
    for line_idx in start_line..=end_line {
        if let Some(line) = lines.get(line_idx)
            && !line.trim().is_empty()
        {
            non_blank.push(line_idx);
        }
    }
    if non_blank.is_empty() {
        return Vec::new();
    }
    let all_commented = non_blank.iter().all(|&i| {
        lines
            .get(i)
            .is_some_and(|line| line[leading_ws(line)..].starts_with(prefix))
    });
    let mut out: Vec<(usize, String)> = Vec::new();
    if all_commented {
        // Uncomment: strip prefix + at most one following space.
        for &i in &non_blank {
            let line = lines.get(i).cloned().unwrap_or_default();
            let ws = leading_ws(&line);
            let rest = &line[ws..];
            let after_prefix = rest.strip_prefix(prefix).unwrap_or(rest);
            let after = after_prefix.strip_prefix(' ').unwrap_or(after_prefix);
            let new_line = format!("{}{}", &line[..ws], after);
            if new_line != line {
                out.push((i, new_line));
            }
        }
    } else {
        // Comment: insert "{prefix} " at the min leading-ws column.
        let min_ws = non_blank
            .iter()
            .map(|&i| leading_ws(lines.get(i).map_or("", |l| l)))
            .min()
            .unwrap_or(0);
        for &i in &non_blank {
            let line = lines.get(i).cloned().unwrap_or_default();
            let ws = leading_ws(&line);
            let col = ws.min(min_ws);
            let new_line = format!("{}{}{}{}", &line[..col], prefix, " ", &line[col..]);
            if new_line != line {
                out.push((i, new_line));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_comment_prefix_rust_and_python_and_sql() {
        assert_eq!(line_comment_prefix(Language::Rust), "//");
        assert_eq!(line_comment_prefix(Language::Python), "#");
        assert_eq!(line_comment_prefix(Language::Sql), "--");
        assert_eq!(line_comment_prefix(Language::Go), "//");
        assert_eq!(line_comment_prefix(Language::PlainText), "//");
    }

    #[test]
    fn toggle_comments_rust_lines() {
        let lines: Vec<String> = vec![
            "fn foo() {".to_string(),
            "    let x = 1;".to_string(),
            "    let y = 2;".to_string(),
            "}".to_string(),
        ];
        // Global min leading-ws is 0 (first line), so `// ` is inserted at col 0.
        let out = toggle_lines_comment(&lines, 0, 3, Language::Rust);
        assert_eq!(out.len(), 4);
        assert_eq!(out[0], (0, "// fn foo() {".to_string()));
        assert_eq!(out[1], (1, "//     let x = 1;".to_string()));
        assert_eq!(out[2], (2, "//     let y = 2;".to_string()));
        assert_eq!(out[3], (3, "// }".to_string()));
    }

    #[test]
    fn toggle_comments_preserves_indent_when_first_is_indented() {
        // First non-blank line is indented → min-ws > 0, so `// ` aligns there.
        let lines: Vec<String> = vec![
            "    fn foo() {".to_string(),
            "        let x = 1;".to_string(),
            "    }".to_string(),
        ];
        let out = toggle_lines_comment(&lines, 0, 2, Language::Rust);
        assert_eq!(out[0], (0, "    // fn foo() {".to_string()));
        assert_eq!(out[1], (1, "    //     let x = 1;".to_string()));
        assert_eq!(out[2], (2, "    // }".to_string()));
    }

    #[test]
    fn toggle_uncomments_when_not_all_commented() {
        let lines: Vec<String> = vec![
            "// fn foo() {".to_string(),
            "    // let x = 1;".to_string(),
            "}".to_string(),
        ];
        // Line 2 ("}") is not commented → comment all at global min-ws 0.
        let out = toggle_lines_comment(&lines, 0, 2, Language::Rust);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0], (0, "// // fn foo() {".to_string()));
        assert_eq!(out[1], (1, "//     // let x = 1;".to_string()));
        assert_eq!(out[2], (2, "// }".to_string()));
    }

    #[test]
    fn toggle_uncomments_fully_commented_range() {
        let lines: Vec<String> = vec!["// a".to_string(), "// b".to_string()];
        let out = toggle_lines_comment(&lines, 0, 1, Language::Rust);
        assert_eq!(out, vec![(0, "a".to_string()), (1, "b".to_string())]);
    }

    #[test]
    fn toggle_skips_blank_lines() {
        let lines: Vec<String> = vec!["code".to_string(), "".to_string(), "more".to_string()];
        let out = toggle_lines_comment(&lines, 0, 2, Language::Python);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0], (0, "# code".to_string()));
        assert_eq!(out[1], (2, "# more".to_string()));
    }

    #[test]
    fn toggle_sql_prefix() {
        let lines: Vec<String> = vec!["SELECT 1".to_string(), "FROM t".to_string()];
        let out = toggle_lines_comment(&lines, 0, 1, Language::Sql);
        assert_eq!(out[0], (0, "-- SELECT 1".to_string()));
        assert_eq!(out[1], (1, "-- FROM t".to_string()));
    }

    #[test]
    fn toggle_empty_range_returns_none() {
        let lines: Vec<String> = vec!["a".to_string()];
        // Empty range: start > end.
        assert!(toggle_lines_comment(&lines, 1, 0, Language::Rust).is_empty());
        // All-blank range: nothing changes.
        let blank: Vec<String> = vec!["".to_string(), "   ".to_string()];
        assert!(toggle_lines_comment(&blank, 0, 1, Language::Rust).is_empty());
    }

    #[test]
    fn toggle_comments_utf8_multi_byte() {
        // "caféLatte" — multi-byte 'é' should not break comment toggling.
        let lines: Vec<String> = vec!["caféLatte".to_string()];
        let out = toggle_lines_comment(&lines, 0, 0, Language::Rust);
        assert_eq!(out, vec![(0, "// caféLatte".to_string())]);

        // Uncomment should restore the original.
        let commented: Vec<String> = vec!["// caféLatte".to_string()];
        let out = toggle_lines_comment(&commented, 0, 0, Language::Rust);
        assert_eq!(out, vec![(0, "caféLatte".to_string())]);
    }

    #[test]
    fn toggle_comments_utf8_leading_multi_byte() {
        // "é_foo" — starts with multi-byte 'é'.
        let lines: Vec<String> = vec!["é_foo".to_string()];
        let out = toggle_lines_comment(&lines, 0, 0, Language::Rust);
        assert_eq!(out, vec![(0, "// é_foo".to_string())]);
    }

    #[test]
    fn toggle_comments_utf8_nbsp_indent() {
        // "\u{00a0}let x = 1;" — NBSP is 2 bytes, counted as leading ws byte offset.
        // `// ` is inserted after the NBSP (at byte offset 2).
        let lines: Vec<String> = vec!["\u{00a0}let x = 1;".to_string()];
        let out = toggle_lines_comment(&lines, 0, 0, Language::Rust);
        assert_eq!(out, vec![(0, "\u{a0}// let x = 1;".to_string())]);
    }
}
