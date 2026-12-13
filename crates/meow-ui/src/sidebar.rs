use gpui::{Background, Div, ParentElement, Styled, div, px};

use crate::theme::Theme;

pub const SIDEBAR_WIDTH: f32 = 240.0;

/// Toggleable file explorer sidebar.
pub fn render_sidebar(sidebar_open: bool, theme: &Theme) -> Div {
    if sidebar_open {
        div()
            .w(px(SIDEBAR_WIDTH))
            .bg(Background::from(gpui::rgb(theme.sidebar_bg)))
            .border_r_1()
            .child(div().p_2().text_sm().child("📁 Explorer"))
    } else {
        div()
    }
}
