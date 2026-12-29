//! Luna dock message stream + setup card (the `Chat` tab content).

use gpui::{
    Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px, relative,
};

use crate::{
    focus_stack::UiLayer, luna::dock_empty_state::render_empty_state, theme::Theme, tokens::*,
    view::EditorView,
};
use meow_engine::luna::{AgentPhase, Role};

/// Compute `(top_fraction, thumb_fraction)` for the vertical scrollbar thumb.
/// Returns `None` when the content does not overflow (`max_h <= 2.0`).
pub(crate) fn compute_scrollbar_fractions(offset_y: f32, max_h: f32) -> Option<(f32, f32)> {
    if max_h <= 2.0 {
        return None;
    }
    let thumb = (360.0 / (360.0 + max_h)).clamp(0.14, 0.85);
    let progress = ((-offset_y) / max_h).clamp(0.0, 1.0);
    let top = progress * (1.0 - thumb);
    Some((top, thumb))
}

/// Message stream: setup card when unconfigured, otherwise the message list.
pub(crate) fn render_luna_stream(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    streaming: bool,
    is_configured: bool,
    phase: AgentPhase,
) -> Div {
    if !is_configured
        && phase != AgentPhase::Clarifying
        && view.luna_ui.pending_diff.is_none()
        && view.luna.session.messages.is_empty()
        && view.luna.tool_traces.is_empty()
    {
        return render_setup_card(cx, theme);
    }
    let messages = &view.luna.session.messages;
    let last_idx = messages.len().saturating_sub(1);

    if messages.is_empty() && view.luna.tool_traces.is_empty() {
        return render_empty_state(cx, theme);
    }

    let pinned = view.luna_ui.chat_pinned_to_bottom;
    if streaming && pinned {
        view.luna_ui.chat_scroll.scroll_to_bottom();
    }
    let offset = view.luna_ui.chat_scroll.offset();
    let max = view.luna_ui.chat_scroll.max_offset();
    let at_bottom = -offset.y >= max.height - gpui::px(24.0);
    if !streaming {
        view.luna_ui.chat_pinned_to_bottom = at_bottom;
    }

    let detached = streaming && !pinned;
    let scrollbar =
        compute_scrollbar_fractions(offset.y.to_f64() as f32, max.height.to_f64() as f32);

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

    if let Some((top_frac, thumb_frac)) = scrollbar {
        stream = stream.child(
            div()
                .absolute()
                .top(px(4.0))
                .bottom(px(4.0))
                .right(px(2.0))
                .w(px(3.0))
                .flex()
                .flex_col()
                .child(div().h(relative(top_frac)))
                .child(
                    div()
                        .w(px(3.0))
                        .h(relative(thumb_frac))
                        .bg(Background::from(gpui::rgb(theme.border_active)))
                        .rounded_none(),
                ),
        );
    }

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
                        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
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

/// Build the stream's children: inline tool traces right before the active
/// assistant turn (or after the latest user turn while streaming before an
/// assistant message exists).
fn render_stream_children(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    messages: &[meow_engine::luna::ChatMessage],
    last_idx: usize,
    streaming: bool,
) -> Vec<Div> {
    let mut children: Vec<Div> = Vec::new();
    let last_is_assistant = last_idx < messages.len() && messages[last_idx].role == Role::Assistant;
    let traces_rendered_before_last = last_is_assistant && !view.luna.tool_traces.is_empty();

    for (i, m) in messages.iter().enumerate() {
        if traces_rendered_before_last && i == last_idx {
            children.push(crate::luna::dock_tool_traces::render_tool_traces_inline(
                view, cx, theme,
            ));
        }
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

    if !traces_rendered_before_last && streaming && !view.luna.tool_traces.is_empty() {
        children.push(crate::luna::dock_tool_traces::render_tool_traces_inline(
            view, cx, theme,
        ));
    }

    children
}

/// Calm empty state shown when no API key is configured for the selected
/// provider. Replaces the old harsh "API key not configured" error banner
/// with a soft corporate empty state and a single crisp "Configure BYOK
/// Provider" action button.
/// Always expands with `.flex_1().min_h_0()` so the composer stays pinned at
/// the bottom of the dock in both Dark and Light themes.
fn render_setup_card(cx: &mut gpui::Context<EditorView>, theme: &Theme) -> Div {
    div()
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_2XL))
        .text_size(px(13.0))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("AI not configured yet"),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(
                    "Add a BYOK provider key or configure a provider to start chatting with Luna.",
                ),
        )
        .child(
            div()
                .mt(px(SPACE_XS))
                .h(px(26.0))
                .px(px(SPACE_LG))
                .flex()
                .items_center()
                .justify_center()
                .bg(Background::from(gpui::rgb(theme.accent)))
                .border_1()
                .border_color(gpui::rgb(theme.accent))
                .rounded_none()
                .text_size(px(TEXT_CHROME))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.accent_fg()))
                .cursor_pointer()
                .hover(|s| s.opacity(0.9))
                .child("Configure BYOK Provider")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.focus_luna_pane();
                        this.luna_ui.settings_open = true;
                        this.luna_ui.settings_focus = 0;
                        this.focus_stack.push(UiLayer::LunaSettings);
                        mut_cx.stop_propagation();
                        mut_cx.notify();
                    }),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::compute_scrollbar_fractions;

    #[test]
    fn scrollbar_hidden_when_content_fits() {
        assert_eq!(compute_scrollbar_fractions(0.0, 0.0), None);
        assert_eq!(compute_scrollbar_fractions(0.0, 1.5), None);
    }

    #[test]
    fn scrollbar_tracks_top_and_bottom_bounds() {
        let (top0, thumb0) = compute_scrollbar_fractions(0.0, 500.0).unwrap();
        assert_eq!(top0, 0.0);
        assert!((0.14..=0.85).contains(&thumb0));

        let (top_end, thumb_end) = compute_scrollbar_fractions(-500.0, 500.0).unwrap();
        assert!((top_end + thumb_end - 1.0).abs() < 1e-4);
    }
}
