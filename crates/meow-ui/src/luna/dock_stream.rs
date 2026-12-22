//! Luna dock message stream + setup card (the `Chat` tab content).

use gpui::{Div, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{AgentPhase, Role};

/// Message stream: setup card when unconfigured, otherwise the message list.
///
/// When clarifying questions are active, the setup card ("API key not
/// configured") is suppressed so the Question Gate + Prompt Proxy bar can
/// breathe cleanly without the redundant empty-state clutter.
pub(crate) fn render_luna_stream(
    view: &mut EditorView,
    theme: &Theme,
    streaming: bool,
    is_configured: bool,
    phase: AgentPhase,
) -> Div {
    if !is_configured && phase != AgentPhase::Clarifying {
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
            crate::luna::message::render_luna_message(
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
