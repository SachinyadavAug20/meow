//! Smart auto-indentation for `o`, `O`, and Enter key presses.
//!
//! Pure UI-layer logic that computes the indentation to insert when opening a
//! new line. Deliberately NOT in `VimEngine`, so the headless nvim-oracle
//! tests (109/109) are untouched.

use meow_core::indent_detection::IndentStyle;

/// Compute the indentation to insert when opening a new line *below* the
/// previous line (`o` in Normal mode).
///
/// Copies `prev_line`'s exact leading whitespace (`' '` / `'\t'`). Trims
/// trailing whitespace and simple trailing `//` comments. If `prev_line` ends
/// with an opener (`{`, `:`, `(`, `[`), appends one indent unit.
pub(crate) fn compute_open_below_indent(prev_line: &str, indent_style: IndentStyle) -> String {
    let leading_ws: String = prev_line
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect();

    // Trim trailing whitespace and a simple trailing `//` comment so the
    // opener check looks at the real end of the line (e.g. `int main() {`
    // even when written as `int main() { // comment`).
    let mut trimmed = prev_line.trim_end();
    if let Some(idx) = trimmed.find("//") {
        trimmed = trimmed[..idx].trim_end();
    }
    let ends_with_opener = matches!(
        trimmed.chars().last(),
        Some('{') | Some(':') | Some('(') | Some('[')
    );

    // Closing delimiters (`}`, `]`, `)`) keep their base indent — no extra
    // level is added even if the line also contains an opener later (e.g.
    // `} else {`).
    if is_closing_delimiter_line(prev_line) {
        leading_ws
    } else if ends_with_opener {
        format!("{leading_ws}{}", indent_unit_str(indent_style))
    } else {
        leading_ws
    }
}

/// Compute the indentation to insert when opening a new line *above* the
/// current line (`O` in Normal mode).
///
/// Copies `cur_line`'s exact leading whitespace so the new line starts at the
/// same column.
pub(crate) fn compute_open_above_indent(cur_line: &str) -> String {
    cur_line
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect()
}

/// Returns `true` when `line` (after trimming leading whitespace) starts with
/// a closing delimiter (`}`, `]`, `)`).
pub(crate) fn is_closing_delimiter_line(line: &str) -> bool {
    matches!(
        line.trim_start().chars().next(),
        Some('}') | Some(']') | Some(')')
    )
}

/// The string to insert for one indent level: `n` spaces for `Spaces(n)`,
/// or one tab for `Tabs(n)`.
pub(crate) fn indent_unit_str(indent_style: IndentStyle) -> String {
    match indent_style {
        IndentStyle::Spaces(n) => " ".repeat(n as usize),
        IndentStyle::Tabs(_) => "\t".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_below_after_brace_opener_spaces4() {
        let indent = compute_open_below_indent("int main() {", IndentStyle::Spaces(4));
        assert_eq!(indent, "    ");
    }

    #[test]
    fn open_below_after_colon_opener_spaces4() {
        let indent = compute_open_below_indent("    def foo():", IndentStyle::Spaces(4));
        assert_eq!(indent, "        ");
    }

    #[test]
    fn open_below_after_brace_opener_spaces2() {
        let indent = compute_open_below_indent("  if (x) {", IndentStyle::Spaces(2));
        assert_eq!(indent, "    ");
    }

    #[test]
    fn open_below_after_brace_opener_tabs4() {
        let indent = compute_open_below_indent("\tfunc main() {", IndentStyle::Tabs(4));
        assert_eq!(indent, "\t\t");
    }

    #[test]
    fn open_below_after_non_opener_keeps_same_indent() {
        let indent = compute_open_below_indent("    std::cout << \"hi\";", IndentStyle::Spaces(4));
        assert_eq!(indent, "    ");
    }

    #[test]
    fn open_below_after_closing_delimiter_keeps_base_indent() {
        let indent = compute_open_below_indent("    }", IndentStyle::Spaces(4));
        assert_eq!(indent, "    ");
    }

    #[test]
    fn open_below_after_closing_delimiter_else_opener_keeps_base_indent() {
        let indent = compute_open_below_indent("    } else {", IndentStyle::Spaces(4));
        assert_eq!(indent, "    ");
    }

    #[test]
    fn open_above_matches_current_line_indent() {
        let indent = compute_open_above_indent("    return 0;");
        assert_eq!(indent, "    ");
    }

    #[test]
    fn open_below_ignores_trailing_comment() {
        let indent = compute_open_below_indent("int main() { // comment", IndentStyle::Spaces(4));
        assert_eq!(indent, "    ");
    }

    #[test]
    fn closing_delimiter_line_detection() {
        assert!(is_closing_delimiter_line("}"));
        assert!(is_closing_delimiter_line("    }"));
        assert!(is_closing_delimiter_line("]"));
        assert!(is_closing_delimiter_line(")"));
        assert!(!is_closing_delimiter_line("{"));
        assert!(!is_closing_delimiter_line("int x = 1;"));
        assert!(!is_closing_delimiter_line(""));
    }

    #[test]
    fn unit_str_spaces_and_tabs() {
        assert_eq!(indent_unit_str(IndentStyle::Spaces(4)), "    ");
        assert_eq!(indent_unit_str(IndentStyle::Spaces(2)), "  ");
        assert_eq!(indent_unit_str(IndentStyle::Tabs(4)), "\t");
    }
}
