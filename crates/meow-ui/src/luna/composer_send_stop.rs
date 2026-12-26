//! Send / Stop button for the Luna composer.

use crate::icons::{chevron_right_icon, close_icon};
use crate::theme::Theme;
use crate::view::EditorView;
use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

/// The crisp Send / Stop button at the right of the composer.
/// Idle: `theme.accent` fill + `theme.accent_fg()` text ("Send").
/// Streaming: `theme.error` fill + `theme.accent_fg()` text ("Stop").
pub(crate) fn render_send_stop_button(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    sending: bool,
) -> Div {
    let (label, icon) = if sending {
        (
            "Stop",
            close_icon(13.0).text_color(gpui::rgb(theme.accent_fg())),
        )
    } else {
        ("Send", chevron_right_icon(13.0, theme.accent_fg()))
    };

    let mut btn = div()
        .w(px(52.0))
        .h(px(26.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.accent_fg()))
        .bg(if sending {
            gpui::Background::from(gpui::rgb(theme.error))
        } else {
            gpui::Background::from(gpui::rgb(theme.accent))
        })
        .rounded_none()
        .child(icon)
        .child(label);

    if sending {
        btn = btn.cursor_pointer().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.luna.stop_stream();
                mut_cx.notify();
            }),
        );
    } else {
        btn = btn.cursor_pointer().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                if !this.luna_ui.chat_input.trim().is_empty() {
                    crate::luna::composer_input::send_luna_message(this, mut_cx);
                }
                mut_cx.notify();
            }),
        );
    }
    btn
}
