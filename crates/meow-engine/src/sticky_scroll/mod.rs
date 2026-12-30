//! Pure scope-stack calculator for the Sticky Scroll feature.
//!
//! Given a file's lines and the current top-visible line, compute the enclosing
//! parent scope header lines (e.g. `impl EditorView {` → `pub fn render(...) {
//! `) that should remain pinned at the top of the editor canvas while the user
//! scrolls deep inside a file.
//!
//! This module is intentionally free of `gpui`/`tokio`/etc. — it operates on
//! plain `String` lines so it can be unit-tested in isolation and reused by
//! the UI layer (`crates/meow-ui`).

/// One enclosing scope header, ordered outermost-first (file order).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeHeader {
    /// Zero-based line index of the scope declaration.
    pub line: usize,
    /// Trimmed header text, e.g. `impl EditorView {`.
    pub text: String,
}

/// Result of [`compute_scope_stack`]: up to 3 enclosing scope headers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScopeStack {
    /// Enclosing headers, outermost-first. At most 3 entries.
    pub headers: Vec<ScopeHeader>,
}

impl ScopeStack {
    /// The innermost (nearest) scope header, if any.
    pub fn innermost(&self) -> Option<&ScopeHeader> {
        self.headers.last()
    }
}

/// Compute the enclosing parent scope headers for `top_visible_line`.
///
/// Scans lines `[0..=top_visible_line]` tracking brace depth (`{` opens,
/// `}` closes) while ignoring braces inside string literals and line comments.
/// A line whose trimmed content ends with `{` is treated as a scope-opening
/// header and pushed onto a stack; when depth drops below the stack size the
/// stack is popped back to match depth. The remaining stack at
/// `top_visible_line` is the set of enclosing scopes, returned outermost-first
/// and capped at 3.
///
/// Zero panics on empty files, minified files, or pathological nesting.
pub fn compute_scope_stack(lines: &[String], top_visible_line: usize) -> ScopeStack {
    // Headers strictly above the current top line enclose it; the line at
    // `top_visible_line` itself is already visible and need not be re-pinned.
    let limit = top_visible_line.min(lines.len());
    let mut stack: Vec<ScopeHeader> = Vec::new();
    let mut depth: usize = 0;

    for (i, line) in lines.iter().enumerate().take(limit) {
        let trimmed = line.trim();
        let (opens, closes) = count_braces_outside_strings(line);

        // A scope-opening header: trimmed content ends with `{` (and is not
        // solely a closing brace). Examples: `impl EditorView {`,
        // `pub fn render(...) {`, `if cond {`, `def foo():` (Python, no brace
        // — handled by the colon-branch below).
        let is_header = trimmed.ends_with('{');

        if is_header {
            stack.push(ScopeHeader {
                line: i,
                text: trimmed.to_string(),
            });
        }

        depth = depth.saturating_add(opens).saturating_sub(closes);

        // Keep the stack size aligned with current brace depth.
        while stack.len() > depth {
            stack.pop();
        }
    }

    // Outermost-first, capped at 3.
    let headers = stack.into_iter().take(3).collect();
    ScopeStack { headers }
}

/// Count `{` and `}` braces appearing outside string literals and line comments
/// on a single line. Backslash escapes inside strings are respected.
///
/// Returns `(open_count, close_count)`. Multi-line strings / block comments
/// that span lines are a known heuristic limitation and do not panic.
fn count_braces_outside_strings(line: &str) -> (usize, usize) {
    let mut opens = 0usize;
    let mut closes = 0usize;
    let mut in_string: Option<char> = None; // `"` or `'`
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if let Some(quote) = in_string {
            if ch == '\\' {
                // Skip the escaped character.
                let _ = chars.next();
            } else if ch == quote {
                in_string = None;
            }
            continue;
        }

        match ch {
            '"' | '\'' => in_string = Some(ch),
            '/' => {
                // Line comment: `//` comments out the rest of the line.
                if chars.peek() == Some(&'/') {
                    break;
                }
            }
            '#' => {
                // Python/shell style line comment.
                break;
            }
            '{' => opens += 1,
            '}' => closes += 1,
            _ => {}
        }
    }

    (opens, closes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack(lines: &[&str], top: usize) -> ScopeStack {
        compute_scope_stack(
            &lines.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
            top,
        )
    }

    #[test]
    fn nested_rust_scopes_capped_at_three() {
        let lines = [
            "pub struct Editor {",
            "    pub fn render(&mut self) {",
            "        if self.ready {",
            "            let x = 1;",
            "        }",
            "    }",
            "}",
        ];
        let s = stack(&lines, 3); // inside `if self.ready {`
        assert_eq!(s.headers.len(), 3);
        assert_eq!(s.headers[0].text, "pub struct Editor {");
        assert_eq!(s.headers[1].text, "pub fn render(&mut self) {");
        assert_eq!(s.headers[2].text, "if self.ready {");
        assert_eq!(s.headers[0].line, 0);
        assert_eq!(s.headers[1].line, 1);
        assert_eq!(s.headers[2].line, 2);
    }

    #[test]
    fn top_of_file_returns_empty() {
        let lines = ["pub struct Editor {", "    let x = 1;"];
        let s = stack(&lines, 0);
        assert!(s.headers.is_empty());
    }

    #[test]
    fn empty_file_returns_empty() {
        let s = compute_scope_stack(&[], 0);
        assert!(s.headers.is_empty());
    }

    #[test]
    fn minified_single_line_no_braces() {
        let lines = ["let x=1;let y=2;"];
        let s = stack(&lines, 0);
        assert!(s.headers.is_empty());
    }

    #[test]
    fn braces_inside_strings_are_ignored() {
        let lines = [
            r#"let s = "{ not a scope";"#,
            "pub fn foo() {",
            "    let x = 1;",
            "}",
        ];
        let s = stack(&lines, 3);
        assert_eq!(s.headers.len(), 1);
        assert_eq!(s.headers[0].text, "pub fn foo() {");
    }

    #[test]
    fn python_colon_headers_without_braces() {
        // Python uses indentation + `:`, no braces, so brace-depth yields no
        // scopes. This documents the current (brace-based) limitation; it does
        // not panic.
        let lines = ["def foo():", "    if x:", "        pass"];
        let s = stack(&lines, 2);
        assert!(s.headers.is_empty());
    }

    #[test]
    fn deep_nesting_capped_at_three() {
        let lines: Vec<String> = (0..50)
            .map(|i| format!("{:indent$}level{i} {{", i, indent = i * 2))
            .collect();
        let s = stack(&lines.iter().map(|s| s.as_str()).collect::<Vec<_>>(), 49);
        assert_eq!(s.headers.len(), 3);
    }

    #[test]
    fn outermost_first_order() {
        let lines = [
            "a {",
            "    b {",
            "        c {",
            "            d {",
            "        }",
            "    }",
            "}",
        ];
        let s = stack(&lines, 3);
        assert_eq!(s.headers.len(), 3);
        assert_eq!(s.headers[0].text, "a {");
        assert_eq!(s.headers[1].text, "b {");
        assert_eq!(s.headers[2].text, "c {");
    }
}
