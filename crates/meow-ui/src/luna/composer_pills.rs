//! Context pill rendering for the Luna composer.
//!
//! Context pills appear above the input and let users attach @file mentions
//! as context. Each pill has a toggleable `pinned` state and a remove button.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    icons::close_icon, luna::composer_context::pill_label_relative, theme::Theme, tokens::*,
    view::EditorView,
};

/// Context pills above the input, each with a remove button. Clicking a pill
/// body toggles its `pinned` state (pinned pills survive `send_luna_message`);
/// clicking `×` removes it. Pinned pills show a `theme.accent` 1px border and
/// a subtle pin glyph.
pub(crate) fn render_context_pills(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if view.luna_ui.context.is_empty() {
        return div();
    }
    div().flex().flex_wrap().gap(px(SPACE_XS)).children(
        view.luna_ui.context.iter().enumerate().map(|(i, pill)| {
            let pinned = pill.pinned;
            let label = pill_label_relative(view, pill);
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border(if pinned { px(1.0) } else { px(0.0) })
                .border_color(if pinned {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.border_subtle)
                })
                .rounded_none()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        // Guard against index shift if a sibling pill was just removed.
                        if let Some(pill) = this.luna_ui.context.get_mut(i) {
                            pill.pinned = !pill.pinned;
                        }
                        mut_cx.notify();
                    }),
                )
                .child(label)
                .child(if pinned {
                    div()
                        .w(px(10.0))
                        .h(px(10.0))
                        .flex_shrink_0()
                        .text_size(px(9.0))
                        .text_color(gpui::rgb(theme.accent))
                        .child("●")
                } else {
                    div()
                })
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(close_icon(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                if i < this.luna_ui.context.len() {
                                    this.luna_ui.context.remove(i);
                                }
                                cx.notify();
                            }),
                        ),
                )
        }),
    )
}
