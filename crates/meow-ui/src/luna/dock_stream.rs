//! Luna dock message stream + setup card (the `Chat` tab content).

use gpui::{Div, ParentElement, SharedString, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{AgentPhase, Role};

/// Message stream: setup card when unconfigured, otherwise the message list.
///
/// When clarifying questions are active, the setup card ("API key not
/// configured") is suppressed so the Question Gate + Prompt Proxy bar can
/// breathe cleanly without the redundant empty-state clutter.
pub(crate) fn render_luna_stream(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    streaming: bool,
    is_configured: bool,
    phase: AgentPhase,
) -> Div {
    if !is_configured && phase != AgentPhase::Clarifying && view.luna_ui.pending_diff.is_none() {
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
        .child(render_tool_traces(view, theme))
        .children(messages.iter().enumerate().map(|(i, m)| {
            crate::luna::message::render_luna_message(
                cx,
                theme,
                m,
                streaming && i == last_idx && m.role == Role::Assistant,
            )
        }))
}

/// Compact tool-execution trace rows shown above the active turn while a live
/// loop is running. Each row is a single crisp `0px` line.
fn render_tool_traces(view: &EditorView, theme: &Theme) -> Div {
    if view.luna.tool_traces.is_empty() {
        return div();
    }
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_LG))
        .children(view.luna.tool_traces.iter().map(|entry| {
            let ok = entry.ok;
            let tool_div = div()
                .px(px(SPACE_XS))
                .py(px(0.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(SharedString::from(entry.tool.clone()));
            let summary_div = div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(SharedString::from(entry.summary.clone()));
            let left = div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .child(tool_div)
                .child(summary_div);
            let status_pill = div()
                .px(px(SPACE_XS))
                .py(px(0.0))
                .h(px(16.0))
                .bg(if ok {
                    gpui::Background::from(gpui::rgb(theme.success))
                } else {
                    gpui::Background::from(gpui::rgb(theme.error))
                })
                .rounded_none()
                .text_size(px(TEXT_MICRO))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.accent_fg()))
                .child(if ok { "OK" } else { "ERR" });
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(8.0))
                .py(px(4.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .child(left)
                .child(status_pill)
        }))
}

/// Setup card shown when no API key is configured for the selected provider.
fn render_setup_card(_view: &EditorView, theme: &Theme) -> Div {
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
        .child(
            div()
                .text_size(px(12.0))
                .child("Set NVIDIA_API_KEY / OPENAI_API_KEY or configure a provider in Settings."),
        )
}
