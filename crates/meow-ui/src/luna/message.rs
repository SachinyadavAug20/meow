//! Rendering for a single chat message bubble in the Luna dock.

use gpui::{Div, ParentElement, Styled, div, px};

use crate::{preview::markdown_render::render_spans, theme::Theme};
use meow_core::luna::{Message, MessageRole};

/// Render one chat message as a themed bubble.
///
/// `is_streaming` is true when this is the last assistant message and a
/// generation is currently in flight (a blinking cursor is appended).
pub(crate) fn render_luna_message(theme: &Theme, message: &Message, is_streaming: bool) -> Div {
    let is_user = message.role == MessageRole::User;

    let mut bubble = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .px(px(12.0))
        .py(px(8.0))
        .text_size(px(13.0))
        .text_color(if is_user {
            gpui::rgb(theme.foreground)
        } else {
            gpui::rgb(theme.fg_primary)
        })
        .bg(if is_user {
            gpui::Background::from(gpui::rgb(theme.bg_elevated))
        } else {
            gpui::Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(if is_user {
            gpui::rgb(theme.border_subtle)
        } else {
            gpui::rgb(theme.border_active)
        })
        .rounded(gpui::px(10.0))
        .max_w(gpui::relative(0.82));

    // Role label (small, muted).
    bubble = bubble.child(
        div()
            .text_size(px(10.0))
            .text_color(gpui::rgb(theme.fg_muted))
            .child(message.role.label().to_string()),
    );

    // Content: rich markdown spans.
    let spans = meow_core::markdown_inline::parse_inline(&message.content);
    bubble = bubble.child(render_spans(theme, &spans, 0));

    // Streaming indicator while generation is in flight.
    if is_streaming {
        bubble = bubble.child(
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.accent))
                .child("▋"),
        );
    }

    // Align: user bubbles right, luna bubbles left.
    let mut row = div().flex().flex_row().w_full().px(px(10.0));
    if is_user {
        row = row.child(div().flex_1()).child(bubble);
    } else {
        row = row.child(bubble).child(div().flex_1());
    }
    row
}
