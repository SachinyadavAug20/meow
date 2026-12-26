//! Tab bar for the Luna dock: compact `0px` buttons with an active `2px`
//! accent bottom stripe.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{luna::dock_tabs::LunaTab, theme::Theme, tokens::*, view::EditorView};

/// Tab bar: compact `0px` buttons with an active `2px` accent bottom stripe.
pub(crate) fn render_luna_tab_bar(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &EditorView,
) -> Div {
    div()
        .flex()
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .children(LunaTab::ALL.into_iter().map(|tab| {
            let active = view.luna_ui.tab == tab;
            div()
                .flex()
                .items_center()
                .px(px(SPACE_MD))
                .py(px(SPACE_SM))
                .text_size(px(12.0))
                .font_weight(if active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(if active {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.fg_secondary)
                })
                .child(tab.label())
                .child(if active {
                    // Active indicator: 2px accent bottom stripe.
                    div()
                        .h(px(ACCENT_STRIPE))
                        .w_full()
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                } else {
                    div()
                })
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        this.luna_ui.tab = tab;
                        mut_cx.notify();
                    }),
                )
        }))
}
