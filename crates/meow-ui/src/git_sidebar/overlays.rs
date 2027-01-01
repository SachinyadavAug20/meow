//! Git sidebar overlays: the read-only unified diff view and the discard
//! confirmation modal.
//!
//! Extracted from `git_sidebar/mod.rs` to keep both files under the 300 LOC
//! cap.

use crate::{
    git_diff_view::render_diff_view,
    modal_shell::{modal_card, modal_shell},
    theme::Theme,
    tokens::{SPACE_MD, SPACE_XS, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};

/// Read-only unified diff overlay rendered over the git sidebar.
pub(crate) fn render_git_diff_overlay(
    view: &mut EditorView,
    theme: &Theme,
    cx: &mut Context<EditorView>,
    path: &str,
    staged: bool,
) -> Div {
    let close = cx.listener(move |this, _, _, mut_cx| {
        this.close_diff(mut_cx);
    });
    let label = if staged {
        "Staged diff"
    } else {
        "Working-tree diff"
    };
    let name = std::path::Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
        .to_string();

    div()
        .absolute()
        .inset_0()
        .size_full()
        .bg(Background::from(gpui::rgb(theme.bg_app)))
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(30.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(SPACE_MD))
                .px(px(SPACE_MD))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .text_size(px(TEXT_CHROME))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::rgb(theme.fg_primary))
                .child(label)
                .child(div().flex_1())
                .child(
                    div()
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(name),
                )
                .child({
                    let mut close_btn = div()
                        .h(px(20.0))
                        .w(px(20.0))
                        .flex_shrink_0()
                        .rounded_none()
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .bg(gpui::transparent_black())
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child("✕");
                    close_btn
                        .interactivity()
                        .on_mouse_down(MouseButton::Left, close);
                    close_btn
                }),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .px(px(SPACE_MD))
                        .py(px(1.0))
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_b_1()
                        .border_color(gpui::rgb(theme.border))
                        .child("Diff mode")
                        .child(div().flex_1())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .cursor_pointer()
                                .rounded_none()
                                .bg(if view.git_sidebar.diff_split_mode {
                                    Background::from(gpui::rgb(theme.accent))
                                } else {
                                    Background::from(gpui::rgb(theme.bg_panel))
                                })
                                .border_1()
                                .border_color(gpui::rgb(theme.border_subtle))
                                .text_size(px(TEXT_MICRO))
                                .text_color(if view.git_sidebar.diff_split_mode {
                                    gpui::rgb(theme.accent_fg())
                                } else {
                                    gpui::rgb(theme.fg_primary)
                                })
                                .child("Unified")
                                .child("|")
                                .child("Split")
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        mut_cx.stop_propagation();
                                        this.git_sidebar.diff_split_mode =
                                            !this.git_sidebar.diff_split_mode;
                                        mut_cx.notify();
                                    }),
                                ),
                        ),
                )
                .child(render_diff_view(
                    &view.git_sidebar.diff_text,
                    theme,
                    view.git_sidebar.diff_split_mode,
                    view.viewport_w,
                )),
        )
}

/// Discard confirmation modal for a working-tree file (FocusStack layered).
pub(crate) fn render_discard_confirm_modal(
    theme: &Theme,
    cx: &mut Context<EditorView>,
    path: &str,
    viewport_w: f32,
    viewport_h: f32,
) -> Div {
    let name = std::path::Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path);
    let discard = cx.listener(move |this, _, _, mut_cx| {
        mut_cx.stop_propagation();
        this.confirm_discard(mut_cx);
    });
    let cancel = cx.listener(move |this, _, _, mut_cx| {
        mut_cx.stop_propagation();
        this.cancel_discard(mut_cx);
    });

    let mut delete_btn = div()
        .h(px(24.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD * 2.0))
        .text_size(px(TEXT_CHROME))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::rgb(theme.accent_fg()))
        .bg(Background::from(gpui::rgb(theme.error)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .child("Discard");
    delete_btn
        .interactivity()
        .on_mouse_down(MouseButton::Left, discard);

    let mut cancel_btn = div()
        .h(px(24.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD * 2.0))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .cursor_pointer()
        .child("Cancel");
    cancel_btn
        .interactivity()
        .on_mouse_down(MouseButton::Left, cancel);

    modal_shell(
        cx,
        modal_card(theme, false, viewport_w, viewport_h)
            .child(
                div()
                    .h(px(crate::tokens::MODAL_HEADER_H))
                    .flex()
                    .items_center()
                    .px(px(SPACE_MD * 2.0))
                    .border_b_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .text_size(px(TEXT_CHROME))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child("Discard changes"),
            )
            .child(
                div()
                    .px(px(SPACE_MD * 2.0))
                    .py(px(SPACE_MD))
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(format!("Discard working-tree changes to \"{name}\"?"))
                    .child(
                        div()
                            .text_size(px(TEXT_MICRO))
                            .text_color(gpui::rgb(theme.fg_muted))
                            .child("This cannot be undone."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row_reverse()
                    .gap(px(SPACE_MD))
                    .px(px(SPACE_MD * 2.0))
                    .py(px(SPACE_MD))
                    .bg(Background::from(gpui::rgb(theme.bg_panel)))
                    .border_t_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .child(delete_btn)
                    .child(cancel_btn),
            ),
        |view, mut_cx| {
            view.cancel_discard(mut_cx);
        },
    )
}
