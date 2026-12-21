//! Right-side Luna dock panel (`Ctrl+L` / activity-rail icon).
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`). Mirrors meow's
//! exact design language: Midnight `#171B24` surfaces, Mint `#A6F0C6` accent,
//! Off-white `#F1F4F8` foreground, Slate `#929BAA` muted, 1px `border_subtle`,
//! zero-radius panels, 4px spacing grid.

use gpui::{Div, ParentElement, Styled, div, px};

use crate::{
    luna::dock_header::render_luna_header, luna::dock_settings::render_luna_settings,
    luna::message::render_luna_message, theme::Theme, tokens::*, view::EditorView,
};
use meow_engine::luna::Role;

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

    // Rough token estimate: ~4 chars per token across assistant messages.
    let total_chars: usize = view
        .luna
        .session
        .messages
        .iter()
        .filter(|m| m.role == Role::Assistant)
        .map(|m| m.text_concat().len())
        .sum::<usize>();
    let tokens = total_chars / 4;

    div()
        .w(px(360.0))
        .h_full()
        .flex_shrink_0()
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col()
        .min_h_0()
        .child(render_luna_header(
            cx,
            theme,
            streaming,
            tokens as u32,
            view,
        ))
        .child(
            // Message stream or settings panel + composer: fills remaining height.
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(if view.luna_settings_open {
                    render_luna_settings(view, cx, theme)
                } else {
                    render_luna_stream(view, theme, streaming, is_configured)
                })
                .child(crate::luna::composer::render_luna_composer(view, cx, theme)),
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
                streaming && i == last_idx && m.role == Role::Assistant,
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
            "Set the {} environment variable or open Settings.",
            view
                .luna
                .config
                .profile()
                .map(|p| p.kind.env_var())
                .unwrap_or("OPENAI_API_KEY")
        )))
}
