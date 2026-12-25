//! Collapsible thinking (reasoning) block for Luna assistant messages.
//!
//! Rendered above the assistant's clean Markdown answer. Collapsed by default
//! so reasoning tokens never pollute the visible reply. Expands to show the
//! full `think` / `reasoning_content` trace in muted monospace.

use crate::{theme::Theme, tokens::*, view::EditorView};
use gpui::{
    Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
    relative,
};
use meow_engine::luna::ChatMessage;

/// Render the thinking block for an assistant message, if it has thinking content.
///
/// `message_index` is the message's position in the session history, used to
/// track expanded/collapsed state in `view.luna_ui.expanded_thinking`.
/// `is_streaming` is true when this is the last assistant message and a
/// generation is currently in flight.
/// `expanded` is the current expanded/collapsed state for this message index.
///
/// Returns `None` when the message has no thinking content (caller skips
/// rendering entirely).
pub(crate) fn render_thinking_block(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    message: &ChatMessage,
    message_index: usize,
    is_streaming: bool,
    expanded: bool,
) -> Option<Div> {
    let thinking = message.thinking_concat();
    if thinking.is_empty() {
        return None;
    }

    let word_count = thinking.split_whitespace().count();
    let label = if expanded {
        format!("▾ Thinking · {word_count} words")
    } else if is_streaming {
        "▸ Thinking…".to_string()
    } else {
        format!("▸ Thinking · {word_count} words")
    };

    let header = div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .text_size(px(TEXT_MICRO))
        .text_color(gpui::rgb(theme.fg_muted))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                if this.luna_ui.expanded_thinking.contains(&message_index) {
                    this.luna_ui.expanded_thinking.remove(&message_index);
                } else {
                    this.luna_ui.expanded_thinking.insert(message_index);
                }
                mut_cx.notify();
            }),
        );

    let mut result = div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .w_full()
        .min_w_0()
        .child(header);

    if expanded {
        result = result.child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .px(px(SPACE_SM))
                .py(px(SPACE_SM))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .border_l_2()
                .border_color(gpui::rgb(theme.accent))
                .rounded_none()
                .text_size(px(11.0))
                .line_height(relative(1.4))
                .text_color(gpui::rgb(theme.fg_muted))
                .font_family(theme.code_font.clone())
                .child(thinking),
        );
    }

    Some(result)
}
