//! Grep snippet rendering: truncated, UTF-8-safe line snippets with the
//! matched substring highlighted. Split out of `overlays_grep_rows.rs` to keep
//! both files under the 300 LOC cap.

use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};

use crate::theme::Theme;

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
/// mid-word hard-clipping in the preview pane header.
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
pub(crate) fn render_snippet(
    line: &str,
    range: &(usize, usize),
    theme: &Theme,
    is_sel: bool,
) -> Div {
    // Trim leading indentation so every result starts at the same X coordinate.
    let snippet = truncate_snippet(line.trim_start(), 30);
    highlight_match(&snippet, range, theme, is_sel)
}

/// Highlight the matched substring within a line.
///
/// Off the selected row the match is set on a `theme.search_match` background
/// with bold `theme.accent` text. On the selected row (solid `theme.accent`
/// pill) the match is bold `accent_fg()` ink underlined inside a subtle
/// `theme.search_current` box so it pops clearly against accent + accent_fg().
///
/// The line is split on UTF-8 char boundaries into `[before, matched, after]`
/// so multi-byte matches never panic or slice mid-rune.
pub(crate) fn highlight_match(
    line: &str,
    range: &(usize, usize),
    theme: &Theme,
    is_sel: bool,
) -> Div {
    let (start, end) = *range;
    let ink = theme.accent_fg();

    // `str::get` instead of indexing: a range that is not a char boundary yields
    // an empty segment rather than panicking mid-render.
    let before = line.get(..start).unwrap_or("");
    let matched = line.get(start..end).unwrap_or("");
    let after = line.get(end..).unwrap_or("");

    let mut row = div()
        .flex()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .flex_row()
        .items_center();
    let base_ink = snippet_base_ink(theme, is_sel);
    if !before.is_empty() {
        row = row.child(
            div()
                .text_color(gpui::rgb(base_ink))
                .child(before.to_string()),
        );
    }
    if !matched.is_empty() {
        let mut mdiv = div()
            .font_weight(FontWeight::BOLD)
            .child(matched.to_string());
        if is_sel {
            mdiv = mdiv
                .text_color(gpui::rgb(ink))
                .underline()
                .bg(Background::from(gpui::rgb(theme.search_current)))
                .px(px(1.0));
        } else {
            mdiv = mdiv
                .text_color(gpui::rgb(theme.accent))
                .bg(Background::from(gpui::rgb(theme.search_match)));
        }
        row = row.child(mdiv);
    }
    if !after.is_empty() {
        row = row.child(
            div()
                .text_color(gpui::rgb(base_ink))
                .child(after.to_string()),
        );
    }
    row
}

/// Color token used for non-matched snippet spans.
pub(crate) fn snippet_base_ink(theme: &Theme, is_sel: bool) -> u32 {
    if is_sel {
        theme.accent_fg()
    } else {
        theme.row_file
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_row_ink_uses_accent_fg() {
        let theme = crate::theme::Theme::default();
        assert_eq!(snippet_base_ink(&theme, true), theme.accent_fg());
        assert_eq!(snippet_base_ink(&theme, false), theme.row_file);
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

    /// Regression: the matched substring must be split on UTF-8 char boundaries
    /// into [before, matched, after] so multi-byte matches never slice mid-rune
    /// or panic on out-of-bounds / non-char-boundary ranges.
    #[test]
    fn highlight_match_splits_utf8_safely() {
        let theme = crate::theme::Theme::default();
        let line = "fn ❤️🦀main() { }";
        // match the multi-byte "🦀" (4 bytes) at chars 2..3
        let _rendered = highlight_match(line, &(9, 13), &theme, false);
    }

    #[test]
    fn highlight_match_clamps_out_of_bounds_range() {
        let theme = crate::theme::Theme::default();
        let line = "short";
        // Range beyond the line length must not panic; clamps to empty match.
        let _rendered = highlight_match(line, &(100, 200), &theme, false);
        let _rendered = highlight_match(line, &(0, 1000), &theme, false);
    }
}
