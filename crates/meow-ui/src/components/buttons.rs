//! Reusable button builders with uniform padding, hover states, and
//! sharp `0px` corners. Built on `theme.*` tokens only — no hardcoded
//! chrome colors.
//!
//! Each builder returns a `Div` so callers can chain additional modifiers
//! (e.g. a different `.px()` / `.py()` / `.text_size()`) to match a specific
//! panel's chrome without changing the shared hover/active surface logic.

use crate::theme::Theme;
use crate::tokens::{SPACE_LG, SPACE_XS, TEXT_UI};
use gpui::{
    Background, Div, FontWeight, InteractiveElement, ParentElement, SharedString, Styled, div, px,
};

/// Primary action button: solid accent surface, hover deepens slightly.
pub fn primary_btn(theme: &Theme, label: impl Into<SharedString>) -> Div {
    div()
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .px(px(SPACE_LG))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_UI))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.accent_fg()))
        .bg(Background::from(gpui::rgb(theme.accent)))
        .child(label.into())
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_active))))
}

/// Secondary (quiet) button: transparent surface with a 1px hairline, hover
/// lifts to `bg_hover`.
pub fn secondary_btn(theme: &Theme, label: impl Into<SharedString>) -> Div {
    div()
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .px(px(SPACE_LG))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_UI))
        .font_weight(FontWeight::SEMIBOLD)
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::transparent_black()))
        .child(label.into())
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
}

/// Dangerous / destructive action: distinct surface so it is never mistaken
/// for a primary action. No hardcoded red — uses `bg_active` for the surface.
pub fn danger_btn(theme: &Theme, label: impl Into<SharedString>) -> Div {
    div()
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .px(px(SPACE_LG))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_UI))
        .font_weight(FontWeight::SEMIBOLD)
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_active)))
        .child(label.into())
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_selected))))
}

/// Icon-only button (e.g. a close or action icon), square and hoverable.
/// `size` is the width/height in px (default callers use `22.0`).
pub fn icon_btn(theme: &Theme, size: f32) -> Div {
    div()
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .w(px(size))
        .h(px(size))
        .bg(Background::from(gpui::transparent_black()))
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
}
