//! Agents tab panel - max parallel agents toggle.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};

/// Max Parallel Agents toggle (1-4).
pub(crate) fn render_max_parallel(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &mut EditorView,
) -> Div {
    let max = view.luna_ui.max_parallel.clamp(1, 4);
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_SM))
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Max Parallel Agents:"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .children((1..=4).map(|n| {
                    let active = max == n;
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(24.0))
                        .h(px(24.0))
                        .rounded_none()
                        .border_1()
                        .border_color(if active {
                            gpui::rgb(theme.accent)
                        } else {
                            gpui::rgb(theme.border_subtle)
                        })
                        .bg(if active {
                            gpui::Background::from(gpui::rgb(theme.accent))
                        } else {
                            gpui::Background::from(gpui::rgb(theme.bg_panel))
                        })
                        .text_size(px(12.0))
                        .text_color(if active {
                            gpui::rgb(theme.accent_fg())
                        } else {
                            gpui::rgb(theme.fg_secondary)
                        })
                        .child(n.to_string())
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                this.luna_ui.max_parallel = n as meow_engine::luna::AgentId;
                                this.luna_coordinator.set_max_concurrent(n as usize);
                                mut_cx.notify();
                            }),
                        )
                })),
        )
}
