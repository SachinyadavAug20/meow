//! Button helpers for the Command Runner drawer.
//!
//! Secondary buttons use `theme.fg_primary` on `theme.bg_elevated` + 1px
//! `theme.border_strong`; the primary "Send to Luna" CTA uses `theme.accent`
//! fill + `theme.accent_fg()` text when output exists, and crisp muted text on
//! `theme.bg_panel` when disabled. All corners are sharp `0px`.

use gpui::prelude::*;
use gpui::{Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, div, px};

use std::sync::atomic::Ordering;

use crate::focus_stack::UiLayer;
use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::EditorView;

/// Render the `$` command input row for the Command Runner tab.
pub(crate) fn render_runner_input_row(
    view: &EditorView,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let input_focused =
        view.focus_stack.top() == UiLayer::CommandRunner || view.runner.focused_input;
    let blink_on = input_focused && view.luna_ui.composer_blink_on;
    let caret = if input_focused {
        div()
            .w(px(2.0))
            .h(px(14.0))
            .flex_shrink_0()
            .rounded_none()
            .bg(if blink_on {
                Background::from(gpui::rgb(theme.accent))
            } else {
                Background::from(gpui::transparent_black())
            })
    } else {
        div()
    };
    let input = view.runner.active_input();
    let text_el = if input.is_empty() {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .flex()
            .items_center()
            .gap(px(2.0))
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_muted))
            .child(caret)
            .child("Type a command (e.g. cargo test --lib)")
    } else {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .flex()
            .items_center()
            .gap(px(2.0))
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_primary))
            .child(input.clone())
            .child(caret)
    };
    div()
        .h(px(30.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_MD))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(if input_focused {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_strong)
        })
        .cursor_text()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |view, _event, window, mut_cx| {
                view.focus_stack.focus_pane(UiLayer::CommandRunner);
                view.runner.focused_input = true;
                window.focus(&view.focus_handle);
                view.reset_composer_blink(mut_cx);
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        )
        .child(
            div()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(if input_focused {
                    theme.accent
                } else {
                    theme.fg_muted
                }))
                .child("$"),
        )
        .child(text_el)
}

/// Primary CTA: attaches the last 80 output lines to the Luna composer.
pub(crate) fn send_to_luna_button(
    view: &mut EditorView,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let has_output = view
        .runner
        .active_tab()
        .is_some_and(|t| !t.output_lines.is_empty());
    let mut btn = div()
        .h(px(20.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .font_weight(FontWeight::BOLD)
        .text_color(if has_output {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_muted)
        })
        .bg(if has_output {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.bg_panel)
        })
        .border_1()
        .border_color(if has_output {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .rounded_none()
        .cursor_pointer()
        .child("Send to Luna")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, mut_cx| {
                let tail: String = this
                    .runner
                    .active_tab()
                    .map(|t| {
                        t.output_lines
                            .iter()
                            .rev()
                            .take(80)
                            .rev()
                            .cloned()
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                if !tail.is_empty() {
                    this.luna_ui.chat_input = format!("[Command Runner output]\n{tail}");
                }
                this.luna_ui.luna_open = true;
                this.focus_luna_pane();
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        );
    if has_output {
        btn = btn.hover(|s| s.opacity(0.9));
    } else {
        btn = btn.hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                .text_color(gpui::rgb(theme.fg_primary))
        });
    }
    btn
}

pub(crate) fn stop_button(theme: &Theme, cx: &mut gpui::Context<EditorView>) -> Div {
    div()
        .h(px(20.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.error))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .child("Stop")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, mut_cx| {
                if let Some(tab) = this.runner.active_tab_mut() {
                    if let Some(c) = &tab.cancel {
                        c.store(true, Ordering::Relaxed);
                    }
                    tab.running = false;
                }
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        )
}

/// Clear button: clears the output pane.
pub(crate) fn clear_button(theme: &Theme, cx: &mut gpui::Context<EditorView>) -> Div {
    div()
        .h(px(20.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .child("Clear")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, mut_cx| {
                if let Some(tab) = this.runner.active_tab_mut() {
                    tab.output_lines.clear();
                    tab.exit_status = None;
                }
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        )
}

/// Close (×) button.
pub(crate) fn close_button(theme: &Theme, cx: &mut gpui::Context<EditorView>) -> Div {
    div()
        .h(px(20.0))
        .w(px(20.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .child("×")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, mut_cx| {
                this.runner.open = false;
                this.focus_editor_pane();
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        )
}
