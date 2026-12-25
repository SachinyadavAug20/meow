//! Luna dock message stream + setup card (the `Chat` tab content).

use gpui::{
    Div, InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    px,
};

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

    // Auto-scroll to the bottom whenever a new user message or assistant delta
    // arrives, so the active turn is always visible.
    if streaming {
        view.luna_ui.chat_scroll.scroll_to_bottom();
    }

    div().flex().flex_col().flex_1().min_h_0().child(
        div()
            .id("luna-chat-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .track_scroll(&view.luna_ui.chat_scroll)
            .px(px(SPACE_LG))
            .py(px(SPACE_MD))
            .gap(px(SPACE_MD))
            .children(render_stream_children(
                view, cx, theme, messages, last_idx, streaming,
            )),
    )
}

/// Build the stream's children: inline tool traces (right before the active
/// turn) followed by all message bubbles.
fn render_stream_children(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    messages: &[meow_engine::luna::ChatMessage],
    last_idx: usize,
    streaming: bool,
) -> Vec<Div> {
    let mut children: Vec<Div> = Vec::new();

    // Render tool traces inline right before the last assistant message, so as
    // the conversation grows and scrolls to the bottom, tool calls are ALWAYS
    // visible right where they happened — never buried at the top of the
    // scrollable area.
    let last_is_assistant = last_idx < messages.len() && messages[last_idx].role == Role::Assistant;
    if streaming && last_is_assistant && !view.luna.tool_traces.is_empty() {
        children.push(render_tool_traces(view, theme));
    }

    for (i, m) in messages.iter().enumerate() {
        children.push(crate::luna::message::render_luna_message(
            view,
            cx,
            theme,
            m,
            i,
            streaming && i == last_idx && m.role == Role::Assistant,
        ));
    }

    children
}

/// Compact tool-execution trace rows shown inline right before the active
/// assistant turn. Each row is a single crisp `0px` line.
///
/// Capped to the latest 8 traces so tool calls never push the assistant's
/// answer off-screen. When there are more, a muted summary row shows how many
/// earlier calls were collapsed.
fn render_tool_traces(view: &EditorView, theme: &Theme) -> Div {
    if view.luna.tool_traces.is_empty() {
        return div();
    }
    const MAX_TRACES: usize = 8;
    let traces = &view.luna.tool_traces;
    let (display_traces, earlier_count) = if traces.len() > MAX_TRACES {
        (
            &traces[traces.len() - MAX_TRACES..],
            traces.len() - MAX_TRACES,
        )
    } else {
        (traces.as_slice(), 0)
    };

    let mut children: Vec<Div> = display_traces
        .iter()
        .map(|entry| {
            let ok = entry.ok;
            let in_flight = entry.output_preview.is_empty() && !ok;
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
                .bg(if in_flight {
                    gpui::Background::from(gpui::rgb(theme.accent))
                } else if ok {
                    gpui::Background::from(gpui::rgb(theme.success))
                } else {
                    gpui::Background::from(gpui::rgb(theme.error))
                })
                .rounded_none()
                .text_size(px(TEXT_MICRO))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.accent_fg()))
                .child(if in_flight {
                    "RUN"
                } else if ok {
                    "OK"
                } else {
                    "ERR"
                });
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
                .flex_shrink_0()
                .w_full()
                .child(left)
                .child(status_pill)
        })
        .collect();
    if earlier_count > 0 {
        children.push(
            div()
                .px(px(SPACE_LG))
                .py(px(4.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(format!("+{earlier_count} earlier tool calls")),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_LG))
        .children(children)
}

/// Setup card shown when no API key is configured for the selected provider.
fn render_setup_card(_view: &mut EditorView, theme: &Theme) -> Div {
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
