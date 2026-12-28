//! Shared UI helpers for the Preferences modal rows.

use crate::tokens::{SPACE_XS, TEXT_MICRO};
use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};

/// ON/OFF chip: solid accent when ON, muted outline when OFF.
pub(crate) fn chip(theme: &crate::theme::Theme, text: &str) -> Div {
    let ink = theme.accent_fg();
    let enabled = text == "ON";
    div()
        .h(px(18.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_XS))
        .rounded_none()
        .bg(if enabled {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.bg_elevated))
        })
        .border_1()
        .border_color(if enabled {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::BOLD)
        .text_color(if enabled {
            gpui::rgb(ink)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .child(text.to_string())
}

/// Small inset `-` / `+` button for numeric settings.
pub(crate) fn inset_button(theme: &crate::theme::Theme, delta: &str) -> Div {
    let ink = theme.accent_fg();
    div()
        .w(px(22.0))
        .h(px(18.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .cursor_pointer()
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::rgb(ink))
        .child(delta.to_string())
}

/// `-` / `+` inset buttons for numeric rows.
pub(crate) fn number_controls(theme: &crate::theme::Theme) -> Div {
    div()
        .flex()
        .gap(px(SPACE_XS))
        .child(inset_button(theme, "-"))
        .child(inset_button(theme, "+"))
}

/// Fixed-width Dark/Light kind pill.
pub(crate) fn kind_pill(theme: &crate::theme::Theme, kind: meow_core::theme::ThemeKind) -> Div {
    div()
        .w(px(38.0))
        .h(px(18.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::MEDIUM)
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(match kind {
            meow_core::theme::ThemeKind::Dark => "Dark",
            meow_core::theme::ThemeKind::Light => "Light",
        })
}

/// Right-aligned value badge showing the current value.
pub(crate) fn value_badge(theme: &crate::theme::Theme, value: &str) -> Div {
    div()
        .w(px(46.0))
        .h(px(18.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_MICRO))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(value.to_string())
}

pub(crate) fn bool_label(enabled: bool) -> &'static str {
    if enabled { "ON" } else { "OFF" }
}
