//! A single modal row — extracted from `modal_shell.rs` to stay under the
//! 300 LOC cap.
//!
//! Every row (selected, hovered, idle) shares identical outer geometry so
//! hover never shifts content. The 2px left accent stripe on selected rows
//! is painted absolutely so selecting a row never shifts its icon/text right.

use crate::theme::Theme;
use crate::tokens::{MODAL_ROW_H, SPACE_LG, SPACE_MD};
use gpui::{Background, Div, InteractiveElement, ParentElement, Styled, div, px};

/// A single modal row. `is_sel` applies the selected surface + left accent bar;
/// hover is applied by the caller via `.hover(...)`.
pub fn modal_row(theme: &Theme, is_sel: bool) -> Div {
    let ink = theme.accent_fg();
    let mut el = div()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        // `.flex_shrink_0() + .min_h()` is mandatory: without it GPUI flexbox
        // compresses rows inside a scrollable modal_list to ~8px, crushing all
        // 43 command rows into an overlapping unreadable stack.
        .flex_shrink_0()
        .h(px(MODAL_ROW_H))
        .min_h(px(MODAL_ROW_H))
        .px(px(SPACE_LG))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(SPACE_MD))
        .cursor_pointer()
        .text_size(px(13.0))
        .rounded_none()
        .text_color(if is_sel {
            gpui::rgb(ink)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if is_sel {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::transparent_black())
        });
    if is_sel {
        el = el
            .border_l(px(2.0))
            .border_color(gpui::transparent_black())
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .w(px(2.0))
                    .bg(Background::from(gpui::rgb(theme.accent))),
            );
    } else {
        el = el.border_l(px(2.0)).border_color(gpui::transparent_black());
        el = el.hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    }
    el
}
