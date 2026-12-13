use gpui::{Background, IntoElement, ParentElement, Styled, div, px};

use crate::theme::Theme;

pub const TAB_BAR_HEIGHT: f32 = 34.0;

/// Inactive tab label color.
pub const TAB_INACTIVE_COLOR: u32 = 0x9aa5b1;

/// Top buffer tab bar.
pub fn render_tab_bar(tab_labels: &[String], theme: &Theme) -> impl IntoElement {
    div()
        .h(px(TAB_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.sidebar_bg)))
        .flex()
        .items_center()
        .pl(px(12.0))
        .children(tab_labels.iter().map(|label| {
            div()
                .text_color(gpui::rgb(TAB_INACTIVE_COLOR))
                .child(label.clone())
        }))
}
