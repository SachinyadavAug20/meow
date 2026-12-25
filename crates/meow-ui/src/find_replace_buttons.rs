//! Find & Replace button/chip helper components, split out of
//! `overlays_replace.rs` to stay under the 300 LOC cap.

use crate::theme::Theme;
use crate::tokens::{TEXT_CHROME, TEXT_MICRO};
use gpui::{Background, Div, FontWeight, ParentElement, SharedString, Styled, div, px};

/// Case / regex toggle chip.
pub(crate) fn toggle_chip(theme: &Theme, label: &str, active: bool) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(24.0))
        .h(px(24.0))
        .bg(if active {
            Background::from(gpui::rgb(theme.bg_elevated))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .text_color(if active {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.fg_primary)
        })
        .cursor_pointer()
        .child(label)
}

/// Prev / Next navigation key.
pub(crate) fn action_key(label: &str, theme: &Theme, _primary: bool) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(24.0))
        .h(px(24.0))
        .bg(Background::from(gpui::rgb(theme.bg_hover)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .cursor_pointer()
        .child(label)
}

/// `[Esc]` bordered keycap.
pub(crate) fn keycap(label: &str, theme: &Theme) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(32.0))
        .h(px(24.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .font_family(theme.code_font.clone())
        .child(label)
}

/// Secondary action button: `bg(theme.bg_elevated)`, `1px border_strong`,
/// `fg_primary` text, `px(8)`, `whitespace_nowrap`.
pub(crate) fn secondary_button(label: &str, theme: &Theme) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(8.0))
        .py(px(6.0))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .child(label)
}

/// Primary CTA button: `bg(theme.accent)`, `accent_fg()` text, `px(10)`,
/// `whitespace_nowrap`.
pub(crate) fn primary_button(label: &str, theme: &Theme) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(10.0))
        .py(px(6.0))
        .bg(Background::from(gpui::rgb(theme.accent)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.accent_fg()))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .child(label)
}
