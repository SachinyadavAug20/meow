//! Luna empty-state onboarding shown when the chat session has no messages yet.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use gpui::Context;

/// Empty-state onboarding: three clickable starter prompts shown when the
/// session has no messages yet. Clicking one fills the composer so the user
/// can send it immediately.
pub(crate) fn render_empty_state(cx: &mut Context<EditorView>, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .flex_1()
        .min_h_0()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_2XL))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("Start a new conversation"),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Ask Luna about your code, files, or workspace."),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_SM))
                .w_full()
                .max_w(px(460.0))
                .children([
                    starter_prompt(cx, theme, "Explain this workspace"),
                    starter_prompt(cx, theme, "Find bugs in current file"),
                    starter_prompt(cx, theme, "Review recent git changes"),
                ]),
        )
}

/// One clickable starter prompt in the empty state. Fills the composer with
/// the prompt text so the user can send it with Enter.
fn starter_prompt(cx: &mut Context<EditorView>, theme: &Theme, label: &'static str) -> Div {
    let label = label.to_string();
    let label_for_click = label.clone();
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(0.0))
        .h(px(24.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                this.luna_ui.chat_input = label_for_click.clone();
                mut_cx.notify();
            }),
        )
        .child(label)
}
