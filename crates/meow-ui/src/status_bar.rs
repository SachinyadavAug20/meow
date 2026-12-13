use gpui::{Background, FontWeight, IntoElement, ParentElement, Styled, div, px};

use crate::theme::Theme;

pub const STATUS_BAR_HEIGHT: f32 = 26.0;

/// Dark text color used on top of the colored mode pill.
const MODE_PILL_TEXT: u32 = 0x1a1b26;
/// Muted separator color.
const SEPARATOR: u32 = 0x565f89;

/// Bottom status bar: mode pill, filename + dirty badge, pending Vim keys,
/// status message, Ln/Col, language badge.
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
        .border_t_1()
        .border_color(gpui::rgb(theme.border))
        .flex()
        .items_center()
        .px(px(10.0))
        .text_sm()
        .child(
            // Mode pill: solid colored background with dark bold text.
            div()
                .px(px(7.0))
                .py(px(1.5))
                .bg(Background::from(gpui::rgb(mode_color)))
                .text_color(gpui::rgb(MODE_PILL_TEXT))
                .font_weight(FontWeight::BOLD)
                .rounded(gpui::px(5.0))
                .child(mode_label.to_string()),
        )
        .child(
            div()
                .px(px(6.0))
                .text_color(gpui::rgb(SEPARATOR))
                .child("|"),
        )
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
                    "-".to_string()
                } else {
                    status_msg.to_string()
                }),
        )
}
