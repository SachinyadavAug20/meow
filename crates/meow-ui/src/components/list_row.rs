//! Standardized compact selectable list/tree row helper.
//! Uniform height, active/selected highlight (`theme.bg_selected`), hover
//! highlight (`theme.bg_hover`), `min_w_0()`, and `cursor_pointer()`.
//! Strict `0px` corners; `theme.*` tokens only.

use crate::theme::Theme;
use crate::tokens::{SPACE_LG, SPACE_XS, TEXT_UI};
use gpui::{Background, Div, InteractiveElement, ParentElement, SharedString, Styled, div, px};

/// A single compact selectable row. `is_selected` applies the selected
/// surface; hover is applied via the returned builder so callers can chain
/// `.on_mouse_down(...)` / `.hover(...)` as needed.
pub fn list_row(theme: &Theme, label: impl Into<SharedString>, is_selected: bool) -> Div {
    let mut el = div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .cursor_pointer()
        .rounded_none()
        .px(px(SPACE_LG))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_UI))
        .text_color(if is_selected {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_primary)
        })
        .bg(if is_selected {
            Background::from(gpui::rgb(theme.bg_selected))
        } else {
            Background::from(gpui::transparent_black())
        })
        .child(label.into());
    if !is_selected {
        el = el.hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    }
    el
}
