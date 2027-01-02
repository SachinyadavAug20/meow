//! Reusable chrome wrappers: panel headers, badges, empty states, and modal
//! cards. Strict `0px` corners, `1px` `theme.border` hairlines, and
//! `theme.*` tokens only — no hardcoded chrome colors.

use crate::theme::Theme;
use crate::tokens::{SPACE_LG, SPACE_MD, SPACE_XS, TEXT_CHROME, TEXT_MICRO};
use gpui::{Background, Div, FontWeight, ParentElement, SharedString, Styled, div, px};

/// A panel header: a title with an optional row of right-aligned action
/// buttons, separated from the body by a 1px `border_subtle` hairline.
pub fn panel_header(
    theme: &Theme,
    title: impl Into<SharedString>,
    right_actions: impl IntoIterator<Item = Div>,
) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .px(px(SPACE_LG))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_CHROME))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(title.into())
        .child(div().flex().gap(px(SPACE_XS)).children(right_actions))
}

/// A small tone badge (compact metadata chip).
pub fn badge(theme: &Theme, label: impl Into<SharedString>, tone: BadgeTone) -> Div {
    let (bg, fg) = match tone {
        BadgeTone::Neutral => (theme.bg_elevated, theme.fg_secondary),
        BadgeTone::Accent => (theme.accent, theme.accent_fg()),
        BadgeTone::Muted => (theme.bg_hover, theme.fg_muted),
    };
    div()
        .rounded_none()
        .px(px(SPACE_XS))
        .py(px(2.0))
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(fg))
        .bg(Background::from(gpui::rgb(bg)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(label.into())
}

/// Tone of a badge.
pub enum BadgeTone {
    Neutral,
    Accent,
    Muted,
}

/// An empty state: a centered muted message. Callers supply the surrounding
/// layout (e.g. `flex_1`, `min_h_0`, padding) so the message integrates into
/// whatever panel or page owns it. `theme.*` tokens only — no hardcoded
/// chrome colors.
pub fn empty_state(theme: &Theme, message: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .flex_1()
        .min_h_0()
        .p(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(message.into())
}

/// A modal card: a rounded-none container of fixed width/height with a
/// `border` hairline and `bg_panel` surface, for wrapping modal content.
pub fn modal_card(theme: &Theme, width: f32, height: f32, content: Div) -> Div {
    div()
        .w(px(width))
        .h(px(height))
        .rounded_none()
        .border_1()
        .border_color(gpui::rgb(theme.border))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .child(content)
}
