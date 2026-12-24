//! Small shared helpers for the Luna diff-review UI.
//! Kept separate so `diff_review.rs` stays under the 300 LOC cap.

use crate::theme::Theme;
use crate::tokens::*;
use gpui::{Div, ParentElement, SharedString, Styled, div, px};

/// Watchdog pill badge shown in the diff header.
pub(crate) fn watchdog_badge(label: &str, theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_XS))
        .py(px(0.0))
        .h(px(16.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_hover)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(9.0))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(SharedString::from(label.to_string()))
}
