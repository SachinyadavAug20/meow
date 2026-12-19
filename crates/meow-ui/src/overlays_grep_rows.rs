//! Live Grep result rows — split out of `overlays_grep.rs` to keep both files
//! well under the 300 LOC cap.
//!
//! Each row is a single compact line in three strictly separated columns:
//!
//! ```text
//! [12px icon] [matched snippet …]  [config.rs:36]
//!               flex_1, ellipsis      max 140px, ellipsis
//! ```
//!
//! The snippet and the path can never collide: the snippet is the only
//! flexible child, the path is capped, and the row itself clips. The full
//! workspace-relative path is shown in the preview pane header instead of the
//! row, so nothing is lost.

use gpui::{
    Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Stateful, Styled, div, px,
};
use meow_engine::grep::{GrepMatch, LiveGrep};

use crate::icons::render_file_icon;
use crate::modal_row::modal_row;
use crate::theme::Theme;
use crate::tokens::{ICON_MD, MODAL_ROW_H, SPACE_MD, SPACE_XS};
use crate::view::EditorView;

/// Maximum number of grep result rows rendered at once.
const VISIBLE_ROWS: usize = 18;

/// Deterministic UTF-8-safe truncation for grep snippets (~30 chars with `…`).
fn truncate_snippet(line: &str, max_chars: usize) -> String {
    if line.chars().count() <= max_chars {
        return line.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    line.chars().take(keep).collect::<String>() + "…"
}

/// Deterministic UTF-8-safe truncation for preview lines (~52–54 chars with
/// `…`). Appends `…` whenever a preview line exceeds `max_chars`, eliminating
/// mid-word hard-clipping in the preview pane.
pub(crate) fn truncate_preview_line(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    text.chars().take(keep).collect::<String>() + "…"
}

/// Render a grep snippet line, truncated to ~30 chars with `…`, with the
/// matched substring highlighted. The snippet is the flexible child so it
/// ellipsizes instead of colliding with the path column.
fn render_snippet(line: &str, range: &(usize, usize), theme: &Theme, is_sel: bool) -> Div {
    // Trim leading indentation so every result starts at the same X coordinate.
    let snippet = truncate_snippet(line.trim_start(), 30);
    let (start, end) = *range;
    let snippet_len = snippet.chars().count();
    let adj_start = start.min(snippet_len);
    let adj_end = end.min(snippet_len).max(adj_start);
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .child(if adj_start < adj_end {
            highlight_match(&snippet, &(adj_start, adj_end), theme, is_sel)
        } else {
            div().text_color(gpui::rgb(theme.row_file)).child(snippet)
        })
}

/// Build the left-pane result rows for the Live Grep modal.
pub(crate) fn build_rows(
    grep: &LiveGrep,
    root_dir: &std::path::Path,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Vec<Stateful<Div>> {
    grep.matches
        .iter()
        .enumerate()
        .take(VISIBLE_ROWS)
        .map(|(i, m)| build_row(grep, i, m, root_dir, theme, cx))
        .collect()
}

fn build_row(
    grep: &LiveGrep,
    i: usize,
    m: &GrepMatch,
    root_dir: &std::path::Path,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Stateful<Div> {
    let is_sel = i == grep.selected;
    let ink = theme.accent_fg();
    let rel = rel_path(m, root_dir);
    let label = path_label(&rel, m.line_num + 1);

    // 14px file icon: `selected` tints it `accent_fg`, so it reads as crisp
    // ink on the solid accent pill instead of disappearing into it. Wrapped in
    // a fixed centered box so all row icons share identical centers.
    let icon = render_file_icon(m.path.to_str().unwrap_or("file"), ICON_MD, is_sel, theme);

    let el = modal_row(theme, is_sel)
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        // Uniform modal row height (30px) with 12px padding and 8px column gap.
        .h(px(MODAL_ROW_H))
        .min_h(px(MODAL_ROW_H))
        .gap(px(SPACE_MD))
        .text_xs()
        .child(
            div()
                .w(px(ICON_MD))
                .h(px(ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(icon),
        )
        .child(render_snippet(&m.line, &m.match_range, theme, is_sel))
        .child(
            div()
                .flex_shrink_0()
                .max_w(px(140.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(11.0))
                .font_weight(if is_sel {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(gpui::rgb(if is_sel { ink } else { theme.fg_secondary }))
                .child(label),
        );

    let path = m.path.clone();
    let line = m.line_num;
    let col = m.col;
    el.id(("grep-row", i)).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, _, _, cx| {
            this.open_file_at(path.clone(), line, col, cx);
            cx.stop_propagation();
        }),
    )
}

/// Right-column label: `basename:line` (e.g. `config.rs:36`). The full
/// relative path lives in the preview pane header, so the row never repeats
/// it and never runs out of room.
pub(crate) fn path_label(rel: &str, line_one_based: usize) -> String {
    let base = std::path::Path::new(rel)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| rel.to_string());
    format!("{base}:{line_one_based}")
}

/// Workspace-relative path of a match, falling back to the full path.
pub(crate) fn rel_path(m: &GrepMatch, root_dir: &std::path::Path) -> String {
    m.path
        .strip_prefix(root_dir)
        .ok()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| m.path.to_string_lossy().to_string())
}

/// Highlight the matched substring within a line.
///
/// Off the selected row the match is bold accent against muted row text. On
/// the solid accent pill the whole line is `accent_fg` — the match is set in
/// semibold so it still reads without putting accent-on-accent text on screen.
pub(crate) fn highlight_match(
    line: &str,
    range: &(usize, usize),
    theme: &Theme,
    is_sel: bool,
) -> Div {
    let (start, end) = *range;
    let ink = theme.accent_fg();
    let base_color = if is_sel { ink } else { theme.row_file };
    let match_color = if is_sel { ink } else { theme.accent };

    // `str::get` instead of indexing: a range that is not a char boundary
    // yields an empty segment rather than panicking mid-render.
    let before = line.get(..start).unwrap_or("");
    let matched = line.get(start..end).unwrap_or("");
    let after = line.get(end..).unwrap_or("");

    let mut row = div().flex().flex_row().items_center();
    if !before.is_empty() {
        row = row.child(
            div()
                .text_color(gpui::rgb(base_color))
                .child(before.to_string()),
        );
    }
    if !matched.is_empty() {
        row = row.child(
            div()
                .text_color(gpui::rgb(match_color))
                .font_weight(if is_sel {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::BOLD
                })
                .child(matched.to_string()),
        );
    }
    if !after.is_empty() {
        row = row.child(
            div()
                .text_color(gpui::rgb(base_color))
                .child(after.to_string()),
        );
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_label_is_basename_and_line_only() {
        assert_eq!(
            path_label("crates/meow-ui/src/config.rs", 36),
            "config.rs:36"
        );
        assert_eq!(path_label("README.md", 1), "README.md:1");
    }

    /// Regression: the row label must not carry the directory — that is what
    /// caused the snippet and path columns to collide and clip mid-character.
    #[test]
    fn path_label_never_contains_a_directory_separator() {
        let label = path_label("crates/meow-core/src/syntax/rust.rs", 12);
        assert!(!label.contains('/'), "label must be basename-only: {label}");
        assert_eq!(label, "rust.rs:12");
    }

    #[test]
    fn truncate_snippet_keeps_short_lines_untouched() {
        assert_eq!(truncate_snippet("short line", 30), "short line");
    }

    #[test]
    fn truncate_snippet_truncates_long_lines_with_ellipsis() {
        let long = "a_very_long_line_that_exceeds_thirty_characters_limit";
        let result = truncate_snippet(long, 30);
        assert!(result.ends_with("…"), "should end with ellipsis: {result}");
        assert!(
            result.chars().count() <= 30,
            "should be <= 30 chars: {result}"
        );
    }

    #[test]
    fn truncate_snippet_respects_utf8_boundaries() {
        let name = "❤️🦀rust_file_with_long_name.rs";
        let result = truncate_snippet(name, 10);
        if result.len() < name.len() {
            assert!(result.ends_with("…"), "should end with ellipsis: {result}");
        }
    }

    #[test]
    fn truncate_preview_line_keeps_short_lines_untouched() {
        assert_eq!(truncate_preview_line("short line", 52), "short line");
    }

    #[test]
    fn truncate_preview_line_truncates_long_lines_with_ellipsis() {
        let long = "a_very_long_preview_line_that_exceeds_fifty_two_characters_limit_here";
        let result = truncate_preview_line(long, 52);
        assert!(result.ends_with("…"), "should end with ellipsis: {result}");
        assert!(
            result.chars().count() <= 52,
            "should be <= 52 chars: {result}"
        );
    }

    #[test]
    fn truncate_preview_line_respects_utf8_boundaries() {
        let name = "❤️🦀rust_file_with_long_name.rs";
        let result = truncate_preview_line(name, 10);
        if result.chars().count() > 10 {
            assert!(result.ends_with("…"), "should end with ellipsis: {result}");
        }
    }
}
