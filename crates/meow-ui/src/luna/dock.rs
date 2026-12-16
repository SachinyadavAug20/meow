//! Right-side Luna dock panel (`Ctrl+L` / activity-rail icon).
//!
//! Mirrors meow's exact design language: Midnight `#171B24` surfaces, Mint
//! `#A6F0C6` accent, Off-white `#F1F4F8` foreground, Slate `#929BAA` muted,
//! 1px `border_subtle`, 10px rounded panels, 4px spacing grid.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    icons::{cat_paw_icon, close_icon, plus_icon},
    luna::composer::render_luna_composer,
    luna::message::render_luna_message,
    theme::Theme,
    tokens::*,
    view::EditorView,
};

/// Toggle the Luna dock open/closed.
pub(crate) fn toggle_luna(view: &mut EditorView) {
    view.luna_open = !view.luna_open;
}

/// Render the Luna dock panel. Returns an empty div when closed.
pub(crate) fn render_luna_dock(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.luna_open {
        return div();
    }

    let streaming = view.luna.streaming;
    let is_configured = view.luna.is_configured();

    div()
        .w(px(360.0))
        .h_full()
        .flex_shrink_0()
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(RADIUS_LG))
        .overflow_hidden()
        .flex()
        .flex_col()
        .min_h_0()
        .child(render_luna_header(cx, theme))
        .child(
            // Message stream + composer: fills remaining height.
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(render_luna_stream(view, theme, streaming, is_configured))
                .child(render_luna_composer(view, cx, theme)),
        )
}

/// Header: title, New Chat, Close.
fn render_luna_header(cx: &mut gpui::Context<EditorView>, theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .child(cat_paw_icon(16.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(theme.foreground))
                        .child("luna"),
                ),
        )
        .child(div().flex_1())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .child(plus_icon(14.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child("New chat"),
                )
                .cursor_pointer()
                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                .rounded(gpui::px(RADIUS_SM))
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.luna.session = meow_core::luna::ChatSession::new(
                            this.luna.config.provider,
                            this.luna.config.model.clone(),
                        );
                        cx.notify();
                    }),
                ),
        )
        .child(
            div()
                .w(px(32.0))
                .h(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .rounded(gpui::px(RADIUS_SM))
                .child(close_icon(14.0))
                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.luna_open = false;
                        cx.notify();
                    }),
                ),
        )
}

/// Message stream: setup card when unconfigured, otherwise the message list.
fn render_luna_stream(
    view: &mut EditorView,
    theme: &Theme,
    streaming: bool,
    is_configured: bool,
) -> Div {
    if !is_configured {
        return render_setup_card(view, theme);
    }
    let messages = &view.luna.session.messages;
    let last_idx = messages.len().saturating_sub(1);
    div()
        .flex_1()
        .min_h_0()
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .gap(px(SPACE_MD))
        .children(messages.iter().enumerate().map(|(i, m)| {
            render_luna_message(
                theme,
                m,
                streaming && i == last_idx && m.role == meow_core::luna::MessageRole::Assistant,
            )
        }))
}

/// Setup card shown when no API key is configured for the selected provider.
fn render_setup_card(view: &EditorView, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_2XL))
        .text_size(px(13.0))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("API key not configured"),
        )
        .child(div().text_size(px(12.0)).child(format!(
            "Set the {} environment variable and restart meow.",
            view.luna.config.provider.env_var()
        )))
}
