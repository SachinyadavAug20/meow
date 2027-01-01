#![allow(dead_code)]
//! Read-only unified / side-by-side diff view for Source Control file changes.
//!
//! Renders a `git diff` (staged or working tree) with line numbers, hunk
//! headers, and add/remove line tinting. Supports two modes:
//! `Unified` (classic single-column unified diff) and `Split` (side-by-side
//! old | new columns with intra-line word-level tinting, rendered in
//! [`crate::diff_ui`]). Sharp `0px` grid, `theme.*` tokens throughout, zero
//! hardcoded hex colors.

#[path = "diff_ui/mod.rs"]
mod diff_ui;

use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_MICRO};
use gpui::{
    Background, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

/// Render mode for the diff view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DiffMode {
    Unified,
    Split,
}

/// Narrow-pane threshold below which side-by-side columns would crush into
/// unreadable slivers, so `Unified` is forced regardless of the toggle.
const DIFF_UNIFIED_FORCE_WIDTH: f32 = 720.0;

/// Effective diff mode for a pane of width `available_w`. Forces `Unified`
/// when the pane is below [`DIFF_UNIFIED_FORCE_WIDTH`] (`720px`) so
/// side-by-side columns never crush into unreadable slivers, even when
/// `split_mode` is toggled on.
pub(crate) fn effective_diff_mode(split_mode: bool, available_w: f32) -> DiffMode {
    if available_w < DIFF_UNIFIED_FORCE_WIDTH {
        DiffMode::Unified
    } else if split_mode {
        DiffMode::Split
    } else {
        DiffMode::Unified
    }
}

/// Render a read-only diff.
///
/// `diff` is the raw unified-diff text. `split_mode` selects side-by-side
/// rendering. `available_w` is the diff pane width in px; when it is below
/// [`DIFF_UNIFIED_FORCE_WIDTH`] (`720px`) `Unified` is forced so side-by-side
/// columns never crush into unreadable slivers. Returns a scrollable container
/// with line numbers and add/remove tinting.
pub(crate) fn render_diff_view(
    diff: &str,
    theme: &Theme,
    split_mode: bool,
    available_w: f32,
) -> Stateful<Div> {
    let mode = effective_diff_mode(split_mode, available_w);
    match mode {
        DiffMode::Unified => render_unified(diff, theme),
        DiffMode::Split => diff_ui::render_split(diff, theme),
    }
}

// --- Unified mode ---------------------------------------------------------

fn render_unified(diff: &str, theme: &Theme) -> Stateful<Div> {
    let lines: Vec<&str> = diff.lines().collect();
    let mut row_divs: Vec<Div> = Vec::new();

    for (i, line) in lines.iter().enumerate() {
        let line_no = i + 1;
        let is_hunk = line.starts_with("@@");
        let is_file_header =
            line.starts_with("diff --git") || line.starts_with("--- ") || line.starts_with("+++ ");
        let is_add = line.starts_with('+') && !is_file_header;
        let is_del = line.starts_with('-') && !is_file_header;

        let (bg, text_color) = if is_add {
            (Some(theme.diff_add_bg), theme.fg_primary)
        } else if is_del {
            (Some(theme.diff_del_bg), theme.fg_primary)
        } else if is_hunk || is_file_header {
            (None, theme.fg_muted)
        } else {
            (None, theme.fg_secondary)
        };

        let mut row = div()
            .flex()
            .flex_row()
            .w_full()
            .min_w_0()
            .px(px(SPACE_MD))
            .py(px(1.0))
            .text_size(px(TEXT_MICRO))
            .font_family(theme.code_font.clone())
            .text_color(gpui::rgb(text_color));

        if let Some(bg) = bg {
            row = row.bg(Background::from(gpui::rgb(bg)));
        }

        let display = if is_hunk || is_file_header {
            line.to_string()
        } else if is_add || is_del {
            line[1..].to_string()
        } else {
            line.to_string()
        };

        row = row
            .child(
                div()
                    .w(px(22.0))
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_line_number))
                    .child(format!("{line_no:>4}")),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(display),
            );

        if is_hunk {
            row = row.font_weight(FontWeight::BOLD);
        }
        row_divs.push(row);
    }

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .id("git-diff-view")
        .overflow_y_scroll()
        .bg(Background::from(gpui::rgb(theme.background)))
        .children(row_divs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_narrow_pane_forces_unified_even_when_split_toggled() {
        // Below 720px: Unified regardless of split_mode.
        assert_eq!(
            effective_diff_mode(true, 719.0),
            DiffMode::Unified,
            "narrow pane forces Unified even with split toggled on"
        );
        assert_eq!(
            effective_diff_mode(false, 100.0),
            DiffMode::Unified,
            "narrow pane stays Unified with split off"
        );
        // At or above 720px: split_mode is respected.
        assert_eq!(
            effective_diff_mode(true, 720.0),
            DiffMode::Split,
            "wide pane honors Split"
        );
        assert_eq!(
            effective_diff_mode(false, 1920.0),
            DiffMode::Unified,
            "wide pane honors Unified"
        );
    }
}
