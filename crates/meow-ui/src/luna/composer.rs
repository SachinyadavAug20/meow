//! Luna composer rendering: context pills, input display, Send/Stop.
//!
//! All `0px` corners (`rounded_none`). Input handling and wake-driven
//! streaming live in `composer_input.rs`.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{icons::close_icon, theme::Theme, tokens::*, view::EditorView};

/// Render the composer strip (context pills + input + Send/Stop).
pub(crate) fn render_luna_composer(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let sending = view.luna.streaming;

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_SM))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .rounded_none()
        .child(render_context_pills(view, cx, theme))
        .child(
            // Input display: shows `luna_input`.
            div()
                .id("luna-composer")
                .cursor_pointer()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .min_h(px(60.0))
                .max_h(px(180.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(13.0))
                .text_color(gpui::rgb(theme.foreground))
                .px(px(SPACE_MD))
                .py(px(SPACE_SM))
                .child(if view.luna_ui.chat_input.is_empty() {
                    div()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Ask luna about your code…")
                } else {
                    div().child(view.luna_ui.chat_input.clone())
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_SM))
                .child(
                    div()
                        .w(px(32.0))
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .rounded_none()
                        .child(close_icon(14.0))
                        .text_color(if sending {
                            gpui::rgb(theme.error)
                        } else {
                            gpui::rgb(theme.accent)
                        })
                        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                if this.luna.streaming {
                                    this.luna.stop_stream();
                                } else if !this.luna_ui.chat_input.trim().is_empty() {
                                    crate::luna::composer_input::send_luna_message(this, cx);
                                }
                                cx.notify();
                            }),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(if sending {
                            "Generating…"
                        } else {
                            "Enter send · Esc close"
                        }),
                ),
        )
}

/// Context pills above the input, each with a remove button.
fn render_context_pills(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if view.luna_ui.context.is_empty() {
        return div();
    }
    div().flex().flex_wrap().gap(px(SPACE_XS)).children(
        view.luna_ui.context.iter().enumerate().map(|(i, pill)| {
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(pill.label())
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(close_icon(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                this.luna_ui.context.remove(i);
                                cx.notify();
                            }),
                        ),
                )
        }),
    )
}
