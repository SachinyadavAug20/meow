//! Source Control commit box: commit message input with caret + Commit and
//! Draft with Luna action buttons.

use crate::focus_stack::UiLayer;
use crate::theme::Theme;
use crate::tokens::{SPACE_MD, SPACE_SM, SPACE_XS, TEXT_CHROME, TEXT_MICRO};
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};

/// Render the commit input box and `Commit` / `Draft with Luna` action row.
pub(super) fn render_commit_box(
    theme: &Theme,
    cx: &mut Context<EditorView>,
    sidebar_focused: bool,
    blink_on: bool,
    commit_input: &str,
    has_staged: bool,
) -> Div {
    let can_commit = has_staged && !commit_input.trim().is_empty();
    let caret = if sidebar_focused {
        div()
            .w(px(2.0))
            .h(px(14.0))
            .flex_shrink_0()
            .rounded_none()
            .bg(if blink_on {
                Background::from(gpui::rgb(theme.accent))
            } else {
                Background::from(gpui::transparent_black())
            })
    } else {
        div()
    };

    let input_box = div()
        .w_full()
        .min_w_0()
        .min_h(px(28.0))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .overflow_hidden()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .text_size(px(TEXT_CHROME))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(if sidebar_focused {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_strong)
        })
        .rounded_none()
        .cursor_text()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, window, mut_cx| {
                this.focus_stack.focus_pane(UiLayer::GitCommit);
                this.git_sidebar.focused_commit = true;
                window.focus(&this.focus_handle);
                this.reset_composer_blink(mut_cx);
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        );

    let input_box = if commit_input.is_empty() {
        input_box.child(caret).child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Type a commit message…"),
        )
    } else {
        input_box
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(commit_input.to_string()),
            )
            .child(caret)
    };

    let mut commit_btn = div()
        .h(px(24.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .font_weight(FontWeight::BOLD)
        .text_color(if can_commit {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_muted)
        })
        .bg(if can_commit {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(if can_commit {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .rounded_none()
        .cursor_pointer()
        .child("Commit")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                this.git_commit_local(mut_cx);
                mut_cx.stop_propagation();
            }),
        );
    if can_commit {
        commit_btn = commit_btn.hover(|s| s.opacity(0.9));
    }

    let draft_btn = div()
        .h(px(24.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .child("Draft with Luna")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                this.draft_commit_with_luna(mut_cx);
                mut_cx.stop_propagation();
            }),
        );

    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(SPACE_MD))
        .px(px(SPACE_MD))
        .py(px(SPACE_MD))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .child(
                    div()
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Commit message"),
                )
                .child(input_box),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(SPACE_MD))
                .child(commit_btn)
                .child(draft_btn),
        )
}
