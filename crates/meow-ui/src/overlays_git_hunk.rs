//! Git hunk popover for the `gp` (preview hunk at cursor) command.
//!
//! A crisp 0px floating popover showing the unified-diff hunk covering the
//! cursor line, with `+`/`-` lines tinted by `theme.diff_add_bg` /
//! `theme.diff_del_bg`. `Esc` closes.

use gpui::{Background, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;

/// Render the git hunk popover if open. Returns an empty div when closed.
pub(crate) fn render_git_hunk_popover(
    view: &EditorView,
    theme: &Theme,
    _window_bounds: gpui::Bounds<gpui::Pixels>,
) -> Div {
    if !view.git_hunk_popover_open || view.git_hunk_lines.is_empty() {
        return div();
    }

    div()
        .absolute()
        .left(px(SPACE_MD))
        .top(px(SPACE_MD))
        .w(px(720.0))
        .max_w(px(720.0))
        .max_h(px(400.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_active))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col()
        .p(px(SPACE_MD))
        .gap(px(SPACE_XS))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child("Git Hunk")
                .child(
                    div()
                        .w(px(20.0))
                        .h(px(20.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .rounded_none()
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child("✕")
                        .on_mouse_down(MouseButton::Left, |_, _, _| {}),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .children(view.git_hunk_lines.iter().map(|line| {
                    let mut text_div = div()
                        .whitespace_nowrap()
                        .text_size(px(TEXT_CHROME))
                        .font_family(theme.code_font.clone());
                    let (prefix, rest) = line.split_at(1);
                    let prefix = prefix.to_string();
                    let rest = rest.to_string();
                    let (bg, text_color) = match prefix.as_str() {
                        "+" => (
                            Background::from(gpui::rgb(theme.diff_add_bg)),
                            gpui::rgb(theme.fg_primary),
                        ),
                        "-" => (
                            Background::from(gpui::rgb(theme.diff_del_bg)),
                            gpui::rgb(theme.fg_primary),
                        ),
                        _ => (
                            Background::from(gpui::rgb(theme.bg_panel)),
                            gpui::rgb(theme.fg_secondary),
                        ),
                    };
                    text_div = text_div.bg(bg).text_color(text_color);
                    text_div = text_div.child(prefix).child(rest);
                    text_div
                })),
        )
}

/// Close the hunk popover.
pub(crate) fn close_git_hunk_popover(view: &mut EditorView) {
    view.git_hunk_popover_open = false;
    view.git_hunk_lines.clear();
}
