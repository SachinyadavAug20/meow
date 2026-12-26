//! Mode pill and active-tools badge for the Luna dock header.
//!
//! The segmented `Controlled | Chat` pill toggles execution mode. The
//! active-tools badge lists which of Luna's five tools are live.

use gpui::{Background, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::LunaMode;

/// `Controlled | Chat` segmented mode pill.
pub(crate) fn render_mode_pill(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &mut EditorView,
) -> Div {
    let controlled = view.luna.luna_mode == LunaMode::Controlled;
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .px(px(SPACE_XS))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_MICRO))
        .text_color(if controlled {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if controlled {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(if controlled {
            "Controlled"
        } else {
            "Direct Chat"
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                let new_mode = if this.luna.luna_mode == LunaMode::Controlled {
                    LunaMode::DirectChat
                } else {
                    LunaMode::Controlled
                };
                this.luna.set_mode(new_mode);
                mut_cx.notify();
            }),
        )
}
