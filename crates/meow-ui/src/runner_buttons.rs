//! Button helpers for the Command Runner drawer.
//!
//! Secondary buttons use `theme.fg_primary` on `theme.bg_elevated` + 1px
//! `theme.border_strong`; the primary "Send to Luna" CTA uses `theme.accent`
/// fill + `theme.accent_fg()` text. All corners are sharp `0px`.
use gpui::prelude::*;
use gpui::{Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, div, px};

use std::sync::atomic::Ordering;

use crate::luna::dock::toggle_luna;
use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::EditorView;

/// Secondary chip button. Clicking sets the input and runs the command.
pub(crate) fn chip(
    theme: &Theme,
    label: &str,
    command: &str,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let command = command.to_string();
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
        .child(label.to_string())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, mut_cx| {
                this.runner.input = command.clone();
                crate::runner_state::run_command(this, command.clone(), mut_cx);
                mut_cx.stop_propagation();
            }),
        )
}

/// Primary CTA: attaches the last 80 output lines to the Luna composer.
pub(crate) fn send_to_luna_button(
    view: &mut EditorView,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let has_output = !view.runner.output_lines.is_empty();
    div()
        .h(px(20.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::rgb(theme.accent_fg()))
        .bg(if has_output {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.bg_elevated)
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .cursor_pointer()
        .child("Send to Luna")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, mut_cx| {
                let tail: String = this
                    .runner
                    .output_lines
                    .iter()
                    .rev()
                    .take(80)
                    .rev()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n");
                if !tail.is_empty() {
                    this.luna_ui.chat_input = format!("[Command Runner output]\n{tail}");
                }
                toggle_luna(this);
                mut_cx.stop_propagation();
            }),
        )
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
        .child("Stop")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, mut_cx| {
                if let Some(c) = &this.runner.cancel {
                    c.store(true, Ordering::Relaxed);
                }
                this.runner.running = false;
                mut_cx.stop_propagation();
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
        .child("Clear")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, mut_cx| {
                this.runner.output_lines.clear();
                this.runner.exit_code = None;
                mut_cx.stop_propagation();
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
        .child("×")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, mut_cx| {
                this.runner.open = false;
                mut_cx.stop_propagation();
            }),
        )
}
