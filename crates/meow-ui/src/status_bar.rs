use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};

use crate::theme::Theme;

pub const STATUS_BAR_HEIGHT: f32 = 26.0;

/// Bottom status bar: soft mode pill, filename + dirty badge, status message,
/// Ln/Col, language badge. No harsh neon blocks, no cramped `|` pipes.
pub fn render_status_bar(
    mode_label: &str,
    mode_color: u32,
    status_text: &str,
    status_msg: &str,
    theme: &Theme,
) -> Div {
    div()
        .h(px(STATUS_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .px(px(12.0))
        .text_sm()
        // Soft tinted mode pill: low-alpha fill of the mode color with
        // saturated text — readable without the harsh solid neon block.
        .child(
            div()
                .px(px(8.0))
                .py(px(1.5))
                .bg(Background::from(theme.mode_pill_bg(mode_color)))
                .text_color(gpui::rgb(mode_color))
                .font_weight(FontWeight::BOLD)
                .rounded(gpui::px(6.0))
                .child(mode_label.to_string()),
        )
        .child(
            div()
                .px(px(8.0))
                .text_color(gpui::rgb(theme.gutter_fg))
                .child(status_text.to_string()),
        )
        .child(div().flex_1())
        .child(
            div()
                .px(px(8.0))
                .text_color(gpui::rgb(theme.sidebar_fg))
                .child(if status_msg.is_empty() {
                    "-".to_string()
                } else {
                    status_msg.to_string()
                }),
        )
        .flex_shrink_0()
}
