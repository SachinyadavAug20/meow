//! Luna dock message stream + setup card (the `Chat` tab content).

use gpui::{
    Div, InteractiveElement, MouseButton, ParentElement, StatefulInteractiveElement, Styled, div,
    px,
};

use crate::{
    luna::dock_empty_state::render_empty_state, theme::Theme, tokens::*, view::EditorView,
};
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

    // Empty-state onboarding: no messages yet and Luna is configured.
    if messages.is_empty() {
        return render_empty_state(cx, theme);
    }

    // Smart auto-scroll: only scroll to the bottom when the reader is pinned
    // to the bottom. Track the pinned state from the scroll offset so we never
    // yank the viewport away while the user is reading earlier messages.
    let pinned = view.luna_ui.chat_pinned_to_bottom;
    if streaming && pinned {
        view.luna_ui.chat_scroll.scroll_to_bottom();
    }
    // Reflect the latest computed pinned state so a manual scroll up detaches.
    let offset = view.luna_ui.chat_scroll.offset();
    let max = view.luna_ui.chat_scroll.max_offset();
    // offset.y goes negative as we scroll down; max.height is total scrollable.
    let at_bottom = -offset.y >= max.height - gpui::px(24.0);
    if !streaming {
        view.luna_ui.chat_pinned_to_bottom = at_bottom;
    }

    let detached = streaming && !pinned;

    let mut stream = div().flex().flex_col().flex_1().min_h_0().relative().child(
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
    );
    // Jump-to-latest pill: shown while detached during streaming.
    if detached {
        stream = stream.child(
            div()
                .absolute()
                .right(px(SPACE_LG))
                .bottom(px(SPACE_MD))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .px(px(SPACE_SM))
                        .py(px(0.0))
                        .h(px(22.0))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded_none()
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                this.luna_ui.chat_scroll.scroll_to_bottom();
                                this.luna_ui.chat_pinned_to_bottom = true;
                                mut_cx.notify();
                            }),
                        )
                        .child("↓ Jump to latest"),
                ),
        );
    }
    stream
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
        let trace_offset = if view.luna.tool_traces.len() > 8 {
            view.luna.tool_traces.len() - 8
        } else {
            0
        };
        children.push(crate::luna::dock_tool_traces::render_tool_traces(
            view,
            cx,
            theme,
            trace_offset,
        ));
    }

    for (i, m) in messages.iter().enumerate() {
        children.push(crate::luna::message::render_luna_message(
            view,
            cx,
            theme,
            m,
            i,
            streaming && i == last_idx && m.role == Role::Assistant,
            i == last_idx,
        ));
    }

    children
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
