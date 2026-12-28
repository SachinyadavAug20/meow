//! Right slot rendering for buffer tabs: the dirty dot and the close `×`.
//!
//! The slot is a fixed `TAB_CLOSE_SIZE` square so tab widths never shift when
//! a file goes dirty or clean. The whole slot is clickable to close the tab.

use gpui::{
    Background, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px,
};

use crate::icons::close_icon;
use crate::theme::Theme;
use crate::tokens::ICON_XS;
use crate::view::EditorView;

pub const TAB_CLOSE_SIZE: f32 = 18.0;

/// Right slot for a dirty tab: dirty dot at rest, × close button on hover.
#[allow(clippy::too_many_arguments)]
pub fn render_dirty_right_slot(
    idx: usize,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Stateful<Div> {
    let mut slot = div()
        .id(("tab-close", idx))
        .w(px(TAB_CLOSE_SIZE))
        .h(px(TAB_CLOSE_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .flex_shrink_0()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .rounded_none()
                .bg(Background::from(gpui::rgb(theme.tab_dirty))),
        );
    slot.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.close_buffer_at(idx, cx);
            cx.stop_propagation();
        }));
    slot
}

/// Right slot for a clean tab: × close button, highlighted on hover.
#[allow(clippy::too_many_arguments)]
pub fn render_close_right_slot(
    idx: usize,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Stateful<Div> {
    let mut slot = div()
        .id(("tab-close", idx))
        .w(px(TAB_CLOSE_SIZE))
        .h(px(TAB_CLOSE_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .flex_shrink_0()
        .child(close_icon(ICON_XS).text_color(gpui::rgb(theme.tab_inactive_text)))
        .text_color(gpui::rgb(theme.tab_inactive_text))
        .hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                .text_color(gpui::rgb(theme.accent))
        });
    slot.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.close_buffer_at(idx, cx);
            cx.stop_propagation();
        }));
    slot
}
