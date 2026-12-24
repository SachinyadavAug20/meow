//! Indentation-style detection and conversion.
//!
//! Pure-Rust, zero `gpui`, unit-testable directly from `meow-core`.

/// Indentation style of a file: tabs or spaces, with a width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndentStyle {
    /// Spaces, with `u8` spaces per indent level.
    Spaces(u8),
    /// Tabs, with `u8` spaces per tab (for display/width purposes).
    Tabs(u8),
}

impl IndentStyle {
    /// Human-readable status label, e.g. `"Spaces: 4"` or `"Tabs: 4"`.
    pub fn status_label(self) -> String {
        match self {
            IndentStyle::Spaces(n) => format!("Spaces: {n}"),
            IndentStyle::Tabs(n) => format!("Tabs: {n}"),
        }
    }

    /// Number of columns per indent level.
    pub fn width(self) -> u8 {
        match self {
            IndentStyle::Spaces(n) | IndentStyle::Tabs(n) => n,
        }
    }

    /// Cycle through `Spaces(4) -> Spaces(2) -> Tabs(4) -> Spaces(4)`.
    pub fn cycle(self) -> Self {
        match self {
            IndentStyle::Spaces(4) => IndentStyle::Spaces(2),
            IndentStyle::Spaces(2) => IndentStyle::Tabs(4),
            _ => IndentStyle::Spaces(4),
        }
    }
}

impl Default for IndentStyle {
    fn default() -> Self {
        IndentStyle::Spaces(4)
    }
}

/// Detect the indentation style of `text`.
///
/// Scans up to the first 200 non-empty indented lines, compares leading-tab
/// vs leading-space lines, and estimates the space width (2 vs 4 via GCD of
/// indentation deltas, defaulting to 4).
pub fn detect_indent(text: &str) -> IndentStyle {
    let mut tab_lines = 0usize;
    let mut space_lines = 0usize;
    let mut indents: Vec<usize> = Vec::new();

    for line in text.lines().take(200) {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let leading = &line[..line.len() - trimmed.len()];
        if leading.is_empty() {
            continue;
        }
        if leading.starts_with('\t') {
            tab_lines += 1;
        } else if leading.starts_with(' ') {
            space_lines += 1;
            indents.push(leading.len());
        }
    }

    if tab_lines > space_lines {
        return IndentStyle::Tabs(4);
    }
    if space_lines == 0 {
        return IndentStyle::Spaces(4);
    }

    // Estimate space width via GCD of indentation deltas.
    let width = estimate_space_width(&indents);
    IndentStyle::Spaces(width)
}

/// Estimate space indent width from observed indent levels via GCD.
fn estimate_space_width(indents: &[usize]) -> u8 {
    if indents.is_empty() {
        return 4;
    }
    let mut g = indents[0];
    for &n in &indents[1..] {
        g = gcd(g, n);
    }
    match g {
        2 => 2,
        4 => 4,
        3 => 3,
        _ if g > 0 => g.min(8) as u8,
        _ => 4,
    }
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Convert the leading whitespace of each line in `text` to `target`.
///
/// Non-leading content is preserved verbatim. Blank lines keep their existing
/// whitespace (or are left empty). A tab contributes `target.width()` columns.
pub fn convert_indentation(text: &str, target: IndentStyle) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let trimmed = line.trim_start();
        let leading = &line[..line.len() - trimmed.len()];
        let n = (target.width() as usize).max(1);
        let total_columns: usize = leading.chars().map(|c| if c == '\t' { n } else { 1 }).sum();
        let new_leading = match target {
            IndentStyle::Spaces(_) => " ".repeat(total_columns),
            IndentStyle::Tabs(_) => {
                let tabs = total_columns / n;
                let spaces = total_columns % n;
                format!("{}{}", "\t".repeat(tabs), " ".repeat(spaces))
            }
        };
        out.push(format!("{new_leading}{trimmed}"));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_two_space_js() {
        let text = "function foo() {\n  const x = 1;\n  if (x) {\n    bar();\n  }\n}\n";
        assert_eq!(detect_indent(text), IndentStyle::Spaces(2));
    }

    #[test]
    fn detect_four_space_rust() {
        let text = "fn foo() {\n    let x = 1;\n    if x {\n        bar();\n    }\n}\n";
        assert_eq!(detect_indent(text), IndentStyle::Spaces(4));
    }

    #[test]
    fn detect_tabs_go() {
        let text = "func foo() {\n\tvar x = 1\n\tif x {\n\t\tbar()\n\t}\n}\n";
        assert_eq!(detect_indent(text), IndentStyle::Tabs(4));
    }

    #[test]
    fn detect_empty_file_defaults() {
        assert_eq!(detect_indent(""), IndentStyle::Spaces(4));
        assert_eq!(detect_indent("\n\n"), IndentStyle::Spaces(4));
    }

    #[test]
    fn detect_no_indent_defaults() {
        assert_eq!(detect_indent("x = 1\ny = 2\n"), IndentStyle::Spaces(4));
    }

    #[test]
    fn status_label_spaces() {
        assert_eq!(IndentStyle::Spaces(4).status_label(), "Spaces: 4");
        assert_eq!(IndentStyle::Spaces(2).status_label(), "Spaces: 2");
    }

    #[test]
    fn status_label_tabs() {
        assert_eq!(IndentStyle::Tabs(4).status_label(), "Tabs: 4");
    }

    #[test]
    fn convert_spaces_to_tabs() {
        let text = "function foo() {\n    const x = 1;\n}\n";
        let result = convert_indentation(text, IndentStyle::Tabs(4));
        assert_eq!(result, "function foo() {\n\tconst x = 1;\n}\n");
    }

    #[test]
    fn convert_tabs_to_spaces() {
        let text = "func foo() {\n\tvar x = 1\n}\n";
        let result = convert_indentation(text, IndentStyle::Spaces(4));
        assert_eq!(result, "func foo() {\n    var x = 1\n}\n");
    }

    #[test]
    fn convert_round_trip_spaces() {
        let text = "fn foo() {\n    let x = 1;\n}\n";
        let to_tabs = convert_indentation(text, IndentStyle::Tabs(4));
        let back = convert_indentation(&to_tabs, IndentStyle::Spaces(4));
        assert_eq!(back, text);
    }

    #[test]
    fn convert_preserves_non_leading_content() {
        let text = "    let x = 1;  // trailing\n";
        let result = convert_indentation(text, IndentStyle::Tabs(4));
        assert_eq!(result, "\tlet x = 1;  // trailing\n");
    }

    #[test]
    fn convert_blank_lines_kept() {
        let text = "fn foo() {\n\n    let x = 1;\n}\n";
        let result = convert_indentation(text, IndentStyle::Tabs(4));
        assert_eq!(result, "fn foo() {\n\n\tlet x = 1;\n}\n");
    }
}
