//! Luna composer: context pills, input display, Send/Stop.
//!
//! While the Luna dock is open, ALL keyboard input is routed to `luna_input`
//! from the global key handler (`view_input.rs`). `Enter` sends, `Shift+Enter`
//! newline, `Backspace` deletes, `Esc` closes the dock.

use gpui::{Div, InteractiveElement, KeyDownEvent, MouseButton, ParentElement, Styled, div, px};

use crate::{icons::close_icon, theme::Theme, tokens::*, view::EditorView};

/// Render the composer strip (context pills + input + Send/Stop).
pub(crate) fn render_luna_composer(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let sending = view.luna.streaming;

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_SM))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .child(render_context_pills(view, cx, theme))
        .child(
            // Input display: shows `luna_input`.
            div()
                .id("luna-composer")
                .cursor_pointer()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .min_h(px(60.0))
                .max_h(px(180.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded(gpui::px(RADIUS_MD))
                .text_size(px(13.0))
                .text_color(gpui::rgb(theme.foreground))
                .px(px(SPACE_MD))
                .py(px(SPACE_SM))
                .child(if view.luna_input.is_empty() {
                    div()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Ask luna about your code…")
                } else {
                    div().child(view.luna_input.clone())
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_SM))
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
                        .text_color(if sending {
                            gpui::rgb(theme.error)
                        } else {
                            gpui::rgb(theme.accent)
                        })
                        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                if this.luna.streaming {
                                    this.luna.stop_stream();
                                } else if !this.luna_input.trim().is_empty() {
                                    send_luna_message(this, cx);
                                }
                                cx.notify();
                            }),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(if sending {
                            "Generating…"
                        } else {
                            "Enter send · Esc close"
                        }),
                ),
        )
}

/// Context pills above the input, each with a remove button.
fn render_context_pills(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if view.luna_context.is_empty() {
        return div();
    }
    div()
        .flex()
        .flex_wrap()
        .gap(px(SPACE_XS))
        .children(view.luna_context.iter().enumerate().map(|(i, pill)| {
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded(gpui::px(RADIUS_SM))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(pill.label())
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(close_icon(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                this.luna_context.remove(i);
                                cx.notify();
                            }),
                        ),
                )
        }))
}

/// Send the current input to the Luna engine and start streaming.
pub(crate) fn send_luna_message(view: &mut EditorView, cx: &mut gpui::Context<EditorView>) {
    let text = std::mem::take(&mut view.luna_input);
    if text.trim().is_empty() {
        return;
    }
    let prefixed = if view.luna_context.is_empty() {
        text
    } else {
        let ctx: String = view
            .luna_context
            .iter()
            .map(|p| format!("[context: {}]", p.label()))
            .collect::<Vec<_>>()
            .join(" ");
        format!("{ctx}\n{text}")
    };
    view.luna.start_stream(&prefixed);
    // Poll the streaming channel every 30 ms until generation ends.
    let weak = cx.entity().downgrade();
    cx.spawn(async move |_this, cx| {
        loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(30))
                .await;
            let view = match weak.upgrade() {
                Some(v) => v,
                None => return,
            };
            let mut changed = false;
            let mut should_stop = false;
            view.update(cx, |view, cx| {
                changed = view.luna.poll_stream();
                should_stop = !view.luna.streaming;
                if changed {
                    cx.notify();
                }
            })
            .ok();
            if should_stop {
                return;
            }
        }
    })
    .detach();
}

/// Route keyboard input to the Luna composer while the dock is open.
pub(crate) fn handle_luna_input(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut gpui::Context<EditorView>,
) {
    let keystroke = &event.keystroke;
    let key = keystroke.key.as_str();
    let shift = keystroke.modifiers.shift;
    match key {
        "enter" if !shift => {
            if !view.luna_input.trim().is_empty() {
                send_luna_message(view, cx);
            }
        }
        "backspace" => {
            view.luna_input.pop();
            cx.notify();
        }
        "escape" => {
            view.luna_open = false;
            cx.notify();
        }
        _ => {}
    }
    // Printable character (from key_char on Wayland/Linux).
    if let Some(ch) = keystroke.key_char.as_deref()
        && !ch.is_empty()
        && ch != "\n"
        && ch != "\r"
        && !key.starts_with('<')
    {
        view.luna_input.push_str(ch);
        cx.notify();
    }
}
