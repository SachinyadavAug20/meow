use gpui::{Background, FontWeight, IntoElement, ParentElement, Styled, div, px};

use crate::theme::Theme;

const STATUS_BAR_HEIGHT: f32 = 26.0;

/// Bottom status bar: mode pill, filename, dirty badge, pending keys, Ln/Col.
pub fn render_status_bar(
    mode_label: &str,
    mode_color: u32,
    status_text: &str,
    status_msg: &str,
    theme: &Theme,
) -> impl IntoElement {
    div()
        .h(px(STATUS_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.status_bg)))
        .flex()
        .items_center()
        .pl(px(12.0))
        .pr(px(12.0))
        .child(
            div()
                .text_color(gpui::rgb(mode_color))
                .font_weight(FontWeight::BOLD)
                .child(mode_label.to_string()),
        )
        .child(div().text_color(gpui::rgb(0x9aa5b1)).child("  |  "))
        .child(
            div()
                .text_color(gpui::rgb(theme.foreground))
                .child(status_text.to_string()),
        )
        .child(div().flex_1())
        .child(
            div()
                .text_color(gpui::rgb(0x9aa5b1))
                .child(if status_msg.is_empty() {
                    "UTF-8".to_string()
                } else {
                    status_msg.to_string()
                }),
        )
}
