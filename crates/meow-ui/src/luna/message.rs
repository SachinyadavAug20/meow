//! Rendering for a single chat message bubble in the Luna dock.
//!
//! Assistant replies are split into Markdown blocks (headings, paragraphs,
//! fenced code blocks, tables, lists, blockquotes, thematic breaks, images)
//! via [`crate::luna::message_markdown`] so every Markdown construct renders
//! cleanly instead of as raw literal text.
//!
//! Reasoning content (`think` / `reasoning_content`) is rendered in a
//! collapsible `0px` thinking block above the answer body, collapsed by
//! default so it never pollutes the visible reply.
//!
//! User messages may contain `[context: <label>]` blocks produced by context
//! pills. These are rendered as compact 1-line chips (fg_muted on bg_elevated,
//! 1px border_subtle, 0px radius) above the user's actual prompt text, so the
//! user bubble stays 2-4 lines tall instead of showing 40 lines of raw file
//! content. The full context content is preserved in the message sent to the
//! LLM.

use crate::luna::composer_retry::retry_last_turn;
use crate::luna::message_markdown::parse_chat_blocks;
use crate::luna::message_markdown_render::render_block;
use crate::luna::message_thinking::render_thinking_block;
use crate::{theme::Theme, tokens::*, view::EditorView};
use gpui::prelude::FluentBuilder;
use gpui::{ClipboardItem, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};
use meow_engine::luna::{ChatMessage, Role};

/// Render one chat message as a themed bubble.
///
/// `message_index` is the message's position in the session history (used for
/// tracking expanded/collapsed thinking state).
/// `is_streaming` is true when this is the last assistant message and a
/// generation is currently in flight (a blinking caret is appended).
/// `is_last` is true when this is the final message in the session (the Retry
/// action is offered on the latest assistant reply).
pub(crate) fn render_luna_message(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    message: &ChatMessage,
    message_index: usize,
    is_streaming: bool,
    is_last: bool,
) -> Div {
    let is_user = message.role == Role::User;
    let expanded = view.luna_ui.expanded_thinking.contains(&message_index);

    let mut bubble = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .px(if is_user { px(SPACE_MD) } else { px(SPACE_LG) })
        .py(if is_user { px(SPACE_SM) } else { px(SPACE_MD) })
        .text_size(px(13.0))
        .text_color(if is_user {
            gpui::rgb(theme.foreground)
        } else {
            gpui::rgb(theme.fg_primary)
        })
        .font_family(if is_user {
            theme.code_font.clone()
        } else {
            theme.ui_font.clone()
        })
        .bg(if is_user {
            gpui::Background::from(gpui::rgb(theme.bg_elevated))
        } else {
            gpui::Background::from(gpui::rgb(theme.bg_panel))
        })
        .rounded_none()
        .when(is_user, |this| {
            this.border_1().border_color(gpui::rgb(theme.border_subtle))
        })
        .rounded_none()
        // Never shrink or collapse: adjacent bubbles never overlap or clip.
        .flex_shrink_0()
        .min_w_0()
        // Give each bubble a concrete width so Taffy never sizes it to
        // max-content (1 word per line). User bubbles are right-aligned cards;
        // assistant bubbles fill the full dock width.
        .w(if is_user {
            gpui::relative(0.82)
        } else {
            gpui::relative(1.0)
        })
        .max_w(if is_user { px(480.0) } else { px(9999.0) })
        .min_w(if is_user { px(64.0) } else { px(0.0) });

    // Role label (small, muted), with a Copy action for assistant replies.
    let role_label = message.role.as_str().to_string();
    let mut header = div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .text_size(px(10.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(role_label);
    if !is_user {
        let copy_text = message.text_concat();
        header = header.child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_XS))
                .py(px(0.0))
                .h(px(18.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_primary))
                .cursor_pointer()
                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        mut_cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone()));
                        this.push_toast(crate::toast::ToastKind::Info, "Copied message", mut_cx);
                        mut_cx.notify();
                    }),
                )
                .child("Copy"),
        );
        // Retry: regenerate the latest assistant reply in one click.
        if is_last {
            header = header.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_XS))
                    .px(px(SPACE_XS))
                    .py(px(0.0))
                    .h(px(18.0))
                    .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .rounded_none()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .cursor_pointer()
                    .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            mut_cx.stop_propagation();
                            retry_last_turn(this, mut_cx);
                        }),
                    )
                    .child("Retry"),
            );
        }
    }
    bubble = bubble.child(header);

    // Thinking block (assistant only): collapsible 0px header above the body.
    if !is_user
        && let Some(thinking_div) =
            render_thinking_block(cx, theme, message, message_index, is_streaming, expanded)
    {
        bubble = bubble.child(thinking_div);
    }

    // Content: split into context chips and regular blocks. Context chips show
    // only the pill label (not the full file content) so the user bubble stays
    // compact.
    let text = message.text_concat();
    let (context_labels, body) = extract_context_blocks(&text);
    for label in &context_labels {
        bubble = bubble.child(render_context_chip(label, theme));
    }

    let blocks = if is_streaming {
        parse_chat_blocks(&body)
    } else {
        view.luna_ui.cached_chat_blocks(&body)
    };
    for (block_idx, block) in blocks.iter().enumerate() {
        bubble = bubble.child(render_block(cx, theme, block, message_index, block_idx));
    }

    // Streaming indicator while generation is in flight.
    if is_streaming {
        bubble = bubble.child(
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.accent))
                .child("▋"),
        );
    }

    // Align: user bubbles right, luna bubbles left.
    let mut row = div()
        .flex()
        .flex_row()
        .w_full()
        .px(px(10.0))
        .flex_shrink_0()
        .min_w_0();
    if is_user {
        row = row.justify_end().child(bubble);
    } else {
        row = row.child(bubble);
    }
    row
}

/// Extract `[context: <label>]` blocks from message text.
///
/// Returns the list of context labels (for rendering as chips) and the
/// remaining body text with the context blocks stripped out.
fn extract_context_blocks(text: &str) -> (Vec<String>, String) {
    let mut labels: Vec<String> = Vec::new();
    let mut body_lines: Vec<&str> = Vec::new();
    let mut skipping = false;

    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("[context: ") {
            // Extract the label up to the closing `]`.
            let label = rest.split(']').next().unwrap_or(rest).to_string();
            labels.push(label);
            skipping = true;
            continue;
        }
        if skipping {
            // Skip content lines until we hit the `---` delimiter or a blank
            // line followed by non-context content.
            if line.trim() == "---" {
                skipping = false;
            }
            continue;
        }
        body_lines.push(line);
    }

    let body = body_lines.join("\n");
    (labels, body)
}

/// Render a compact context chip: 1-line, fg_muted on bg_elevated, 1px
/// border_subtle, 0px radius.
fn render_context_chip(label: &str, theme: &Theme) -> Div {
    div()
        .px(px(SPACE_XS))
        .py(px(0.0))
        .h(px(20.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(format!("context: {label}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_context_blocks_pulls_labels_and_leaves_body() {
        let text = "[context: AGENTS.md#2-32]\n3: let x = 1;\n4: let y = 2;\n---\n\nWhat is x + y?";
        let (labels, body) = extract_context_blocks(text);
        assert_eq!(labels, vec!["AGENTS.md#2-32".to_string()]);
        // Body should not contain the context content, just the user prompt.
        assert!(!body.contains("let x = 1"));
        assert!(!body.contains("let y = 2"));
        assert!(body.contains("What is x + y?"));
    }

    #[test]
    fn extract_context_blocks_multiple_contexts() {
        let text = "[context: src/main.rs]\nfn main() {}\n---\n[context: src/lib.rs]\npub fn foo() {}\n---\n\nHello";
        let (labels, body) = extract_context_blocks(text);
        assert_eq!(
            labels,
            vec!["src/main.rs".to_string(), "src/lib.rs".to_string()]
        );
        assert!(!body.contains("fn main"));
        assert!(!body.contains("pub fn foo"));
        assert!(body.contains("Hello"));
    }

    #[test]
    fn extract_context_blocks_no_context_passes_through() {
        let text = "Just a regular question";
        let (labels, body) = extract_context_blocks(text);
        assert!(labels.is_empty());
        assert_eq!(body, "Just a regular question");
    }
}
