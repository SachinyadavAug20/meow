//! Compiler-style diagnostic link parsing (`path:line[:col]`).
//!
//! Used by the Command Runner so a matched diagnostic line can be rendered as
//! a clickable span that jumps straight to the file, line, and column.

use crate::theme::Theme;
use crate::tokens::TEXT_CHROME;
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Stateful, Styled,
    div, font, px,
};

/// Parse a compiler-style diagnostic link `path:line[:col]` from an output
/// line, returning `(path, line, col)` where `col` is `None` when absent.
///
/// Only matches when the path has a file extension (so bare `foo:10` is not a
/// link) and the line/column are non-negative integers. Works for Unix and
/// Windows paths and is UTF-8 safe.
pub(crate) fn parse_output_link(line: &str) -> Option<(String, usize, Option<usize>)> {
    // Scan colons left to right. A colon begins a link when what follows is a
    // non-negative integer line number, optionally followed by `:col`. The
    // first such colon whose preceding path has a file extension wins.
    let mut colon_search = 0;
    while let Some(colon) = line[colon_search..].find(':') {
        let abs_colon = colon_search + colon;
        let after = &line[abs_colon + 1..];
        let digit_end = after.chars().take_while(|c| c.is_ascii_digit()).count();
        if digit_end == 0 {
            colon_search = abs_colon + 1;
            continue;
        }
        let line_no: usize = after[..digit_end].parse().ok()?;
        let rest = &after[digit_end..];
        let col = if let Some(after_colon) = rest.strip_prefix(':') {
            let col_digit_end = after_colon
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .count();
            if col_digit_end == 0 {
                // A colon after the line number without a column number is not
                // a valid link; keep scanning.
                colon_search = abs_colon + 1;
                continue;
            }
            Some(after_colon[..col_digit_end].parse().ok()?)
        } else {
            None
        };
        let path = &line[..abs_colon];
        if has_file_extension(path) {
            return Some((path.to_string(), line_no, col));
        }
        colon_search = abs_colon + 1;
    }
    None
}

/// Like [`parse_output_link`], but also returns the text before and after the
/// matched `path:line[:col]` so a renderer can draw the matched portion as a
/// clickable accent-colored span surrounded by the original plain text.
///
/// `path` is the file name (everything before the matching colon). `prefix` is
/// the text before the path and `suffix` is everything after the matched link.
pub(crate) fn parse_output_link_parts(
    line: &str,
) -> Option<(String, String, usize, Option<usize>, String)> {
    let (path, line_no, col) = parse_output_link(line)?;
    // Scan colons left to right to find the colon that begins the matched
    // `:line[:col]` suffix whose preceding text ends in `path`.
    let mut colon_search = 0;
    let mut abs_colon = 0usize;
    while let Some(colon) = line[colon_search..].find(':') {
        let candidate = colon_search + colon;
        let after = &line[candidate + 1..];
        let digit_end = after.chars().take_while(|c| c.is_ascii_digit()).count();
        if digit_end == 0 {
            colon_search = candidate + 1;
            continue;
        }
        let ok_line: usize = after[..digit_end].parse().ok()?;
        let rest = &after[digit_end..];
        let ok_col = if let Some(after_colon) = rest.strip_prefix(':') {
            let cd = after_colon
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .count();
            if cd == 0 {
                colon_search = candidate + 1;
                continue;
            }
            Some(after_colon[..cd].parse().ok()?)
        } else {
            None
        };
        if ok_line == line_no && ok_col == col && line[..candidate].ends_with(path.as_str()) {
            abs_colon = candidate;
            break;
        }
        colon_search = candidate + 1;
    }
    // `path` ends at `abs_colon`; walk backward over path characters to find
    // where the file name begins, so we can split off any leading prefix.
    let mut path_start = abs_colon;
    while path_start > 0 {
        let prev = path_start - 1;
        let c = line[prev..].chars().next().unwrap();
        if c.is_whitespace() || c == ':' {
            break;
        }
        path_start = prev;
    }
    let prefix = line[..path_start].to_string();
    // The link text is `path:line[:col]` starting at `path_start`.
    let after_colon = &line[abs_colon + 1..];
    let digit_end = after_colon
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .count();
    let mut link_end = abs_colon + 1 + digit_end;
    if let Some(c) = col {
        let col_str = c.to_string();
        if line[link_end..].starts_with(':') && line[link_end + 1..].starts_with(&col_str) {
            link_end += 1 + col_str.len();
        }
    }
    let suffix = line[link_end.min(line.len())..].to_string();
    Some((prefix, path.to_string(), line_no, col, suffix))
}

/// Whether `path` has a file extension (a `.` after the last path separator).
#[allow(dead_code, clippy::manual_pattern_char_comparison)]
fn has_file_extension(path: &str) -> bool {
    let name = path
        .rsplit(|c| c == '/' || c == '\\')
        .next()
        .unwrap_or(path);
    name.contains('.') && !name.starts_with('.') && name != "."
}

/// Render a single runner output line. If the line contains a compiler-style
/// `path:line[:col]` diagnostic, the matched portion renders as an
/// accent-colored clickable span that opens the file at `(line, col)`;
/// otherwise the line renders as plain monospace text.
pub(crate) fn render_runner_output_line(
    view: &EditorView,
    theme: &Theme,
    cx: &mut Context<EditorView>,
    i: usize,
    line: &str,
) -> Stateful<Div> {
    // Own `line` so the returned `Stateful<Div>` owns all its text and does not
    // borrow the caller's buffer.
    let line = line.to_string();
    if let Some((prefix, path, line_no, col, suffix)) = parse_output_link_parts(&line) {
        let jump_path = view
            .session
            .workspace
            .root_dir
            .as_deref()
            .map(|r| r.join(&path))
            .unwrap_or_else(|| std::path::PathBuf::from(&path));
        return div()
            .id(("runner-line", i))
            .flex()
            .flex_row()
            .items_center()
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_primary))
            .font(font(theme.code_font.clone()))
            .child(prefix.clone())
            .child(
                div()
                    .text_color(gpui::rgb(theme.accent))
                    .child(format!(
                        "{}:{}{}",
                        path,
                        line_no,
                        col.map(|c| format!(":{c}")).unwrap_or_default()
                    ))
                    .cursor_pointer()
                    .hover(|s| {
                        s.text_color(gpui::rgb(theme.accent_fg()))
                            .bg(Background::from(gpui::rgb(theme.bg_hover)))
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            this.open_file_at(jump_path.clone(), line_no, col.unwrap_or(0), mut_cx);
                            mut_cx.stop_propagation();
                            mut_cx.notify();
                        }),
                    ),
            )
            .child(suffix);
    }
    div().id(("runner-line", i)).child(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_output_link_unix_line_only() {
        assert_eq!(
            parse_output_link("src/main.rs:10"),
            Some(("src/main.rs".to_string(), 10, None))
        );
    }

    #[test]
    fn parse_output_link_unix_line_and_col() {
        assert_eq!(
            parse_output_link("crates/meow-ui/src/runner_state.rs:42:7"),
            Some((
                "crates/meow-ui/src/runner_state.rs".to_string(),
                42,
                Some(7),
            ))
        );
    }

    #[test]
    fn parse_output_link_zero_line() {
        assert_eq!(
            parse_output_link("main.rs:0"),
            Some(("main.rs".to_string(), 0, None))
        );
    }

    #[test]
    fn parse_output_link_windows() {
        assert_eq!(
            parse_output_link(r#"C:\Users\foo\bar.rs:10"#),
            Some((r#"C:\Users\foo\bar.rs"#.to_string(), 10, None))
        );
    }
    #[test]
    fn parse_output_link_utf8() {
        assert_eq!(
            parse_output_link("src/ファイル.rs:10"),
            Some(("src/ファイル.rs".to_string(), 10, None))
        );
    }
    #[test]
    fn parse_output_link_rejects_no_extension() {
        assert!(parse_output_link("foo:10").is_none());
        assert!(parse_output_link("foo:10:5").is_none());
        assert!(parse_output_link(".bashrc:10").is_none());
    }
    #[test]
    fn parse_output_link_rejects_invalid_digits() {
        assert!(parse_output_link("foo.bar:10:abc").is_none());
    }
    #[test]
    fn parse_output_link_rejects_non_links() {
        assert!(parse_output_link("no link here").is_none());
        assert!(parse_output_link("").is_none());
        assert!(parse_output_link("version:1.0.0").is_none());
    }
    #[test]
    fn parse_output_link_trailing_text() {
        assert_eq!(
            parse_output_link("src/lib.rs:10:5: error: unused variable"),
            Some(("src/lib.rs".to_string(), 10, Some(5)))
        );
    }

    #[test]
    fn parse_output_link_parts_splits_prefix_and_suffix() {
        // `parse_output_link` treats everything before the matching colon as
        // the path, so a leading prefix becomes part of `path`.
        assert_eq!(
            parse_output_link_parts("Compiling src/lib.rs:10:5 warning: unused"),
            Some((
                "Compiling ".to_string(),
                "Compiling src/lib.rs".to_string(),
                10,
                Some(5),
                " warning: unused".to_string(),
            ))
        );
        assert_eq!(
            parse_output_link_parts("src/main.rs:10"),
            Some((
                "".to_string(),
                "src/main.rs".to_string(),
                10,
                None,
                "".to_string()
            ))
        );
    }

    #[test]
    fn parse_output_link_parts_rejects_non_links() {
        assert!(parse_output_link_parts("no link here").is_none());
    }
}
