//! Dismissible Luna error banner shown above the composer when
//! `view.luna.error` is set (API failures: 401, 429, 400, network, etc.).
//!
//! Retry resends the last user turn; Settings opens the Luna settings panel;
//! × clears the error. All colors use `theme.*` tokens on the sharp `0px`
//! grid.

use std::sync::Arc;

use gpui::{
    Background, Div, InteractiveElement, MouseButton, ParentElement, SharedString, Styled, div, px,
};

use crate::{
    luna::composer_context::drain_and_reload_modified_files, theme::Theme, tokens::*,
    view::EditorView,
};
use meow_engine::luna::{Role, WakeCallback};

/// A crisp, dismissible error banner shown above the composer whenever
/// `view.luna.error` is set (API failures: 401, 429, 400, network, etc.).
/// Surfaces the clean human-readable message with a `theme.error` left stripe
/// plus Retry / Settings / × actions.
pub(crate) fn render_luna_error_banner(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let Some(error) = &view.luna.error else {
        return div();
    };
    let last_user_prompt: Option<String> = view
        .luna
        .session
        .messages
        .iter()
        .rev()
        .find(|m| m.role == Role::User)
        .map(|m| m.text_concat());

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(SPACE_XS))
        .w_full()
        .min_w_0()
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child(
            div()
                .w(px(3.0))
                .flex_shrink_0()
                .bg(gpui::Background::from(gpui::rgb(theme.error)))
                .rounded_none(),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(SharedString::from(error.clone())),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .flex_shrink_0()
                .child(error_button(
                    cx,
                    theme,
                    "Retry",
                    move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        if let Some(prompt) = last_user_prompt.clone()
                            && !prompt.trim().is_empty()
                        {
                            let (wake_tx, wake_rx) = std::sync::mpsc::channel::<()>();
                            let wake_rx = Arc::new(std::sync::Mutex::new(wake_rx));
                            let wake: WakeCallback = Arc::new(move || {
                                let _ = wake_tx.send(());
                            });
                            this.luna.start_stream(&prompt, wake);
                            this.luna.error = None;
                            let weak = mut_cx.entity().downgrade();
                            let wake_rx_for_task = wake_rx.clone();
                            mut_cx
                                .spawn(async move |_this, cx| {
                                    loop {
                                        cx.background_executor()
                                            .timer(std::time::Duration::from_millis(25))
                                            .await;
                                        let wake_rx_for_task = wake_rx_for_task.clone();
                                        let _ = cx
                                            .background_executor()
                                            .spawn(async move {
                                                let guard = wake_rx_for_task
                                                    .lock()
                                                    .unwrap_or_else(|e| e.into_inner());
                                                while guard.try_recv().is_ok() {}
                                            })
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
                                            drain_and_reload_modified_files(view, cx);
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
                        mut_cx.notify();
                    },
                ))
                .child(error_button(
                    cx,
                    theme,
                    "Settings",
                    move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        this.luna_ui.settings_open = true;
                        this.luna.error = None;
                        mut_cx.notify();
                    },
                ))
                .child(error_button(cx, theme, "×", move |this, _, _, mut_cx| {
                    mut_cx.stop_propagation();
                    this.luna.error = None;
                    mut_cx.notify();
                })),
        )
}

/// One muted text action button in the error banner.
pub(crate) fn error_button(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    label: &'static str,
    on_click: impl Fn(
        &mut EditorView,
        &gpui::MouseDownEvent,
        &mut gpui::Window,
        &mut gpui::Context<EditorView>,
    ) + 'static,
) -> Div {
    div()
        .px(px(SPACE_XS))
        .py(px(0.0))
        .h(px(20.0))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .on_mouse_down(MouseButton::Left, cx.listener(on_click))
        .child(label)
}
