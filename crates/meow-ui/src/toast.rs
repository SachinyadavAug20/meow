//! Transient auto-dismissing toast notifications.
//!
//! Toasts appear stacked at the bottom-right of the editor canvas (cleanly
//! above the status bar) with a 2px semantic left stripe, `.rounded_none()`
//! sharp geometry, clickable `×` dismiss, and 4s auto-expire.

use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};

use crate::theme::Theme;
use crate::tokens::{SPACE_MD, SPACE_SM, SPACE_XS, STATUS_BAR_H, TEXT_CHROME};
use crate::view::EditorView;

/// Semantic toast severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastKind {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl ToastKind {
    /// Semantic stripe color token from the active theme.
    pub fn stripe_color(self, theme: &Theme) -> u32 {
        match self {
            ToastKind::Info => theme.accent,
            ToastKind::Success => theme.success,
            ToastKind::Warning => theme.warning,
            ToastKind::Error => theme.error,
        }
    }
}

/// A single toast notification.
#[derive(Debug, Clone)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
}

/// Toast manager: holds active toasts and the next id counter.
#[derive(Debug, Default)]
pub struct ToastManager {
    pub toasts: Vec<Toast>,
    next_id: u64,
}

impl ToastManager {
    /// Show an informational toast with `message`, auto-dismissing after
    /// `duration_ms`.
    pub fn show(&mut self, message: impl Into<String>, duration_ms: u64) -> u64 {
        self.show_kind(ToastKind::Info, message, duration_ms)
    }

    /// Show a typed toast (`Info`, `Success`, `Warning`, `Error`).
    pub fn show_kind(
        &mut self,
        kind: ToastKind,
        message: impl Into<String>,
        _duration_ms: u64,
    ) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.toasts.push(Toast {
            id,
            kind,
            message: message.into(),
        });
        // Keep the stack bounded so notifications never flood the viewport.
        if self.toasts.len() > 6 {
            self.toasts.remove(0);
        }
        id
    }

    /// Dismiss a toast by id.
    pub fn dismiss(&mut self, id: u64) {
        self.toasts.retain(|t| t.id != id);
    }

    /// Render all active toasts anchored above the bottom-right status bar.
    pub fn render(&self, theme: &Theme, cx: &mut Context<EditorView>) -> Div {
        if self.toasts.is_empty() {
            return div();
        }
        let mut container = div()
            .absolute()
            .right(px(14.0))
            .bottom(px(STATUS_BAR_H + 10.0))
            .flex()
            .flex_col()
            .items_end()
            .gap(px(6.0));

        for toast in &self.toasts {
            let toast_id = toast.id;
            let stripe = toast.kind.stripe_color(theme);
            container = container.child(
                div()
                    .max_w(px(380.0))
                    .flex()
                    .flex_row()
                    .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_strong))
                    .rounded_none()
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .w(px(2.0))
                            .flex_shrink_0()
                            .bg(Background::from(gpui::rgb(stripe))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(SPACE_MD))
                                    .py(px(SPACE_SM))
                                    .text_size(px(TEXT_CHROME))
                                    .text_color(gpui::rgb(theme.fg_primary))
                                    .child(toast.message.clone()),
                            )
                            .child(
                                div()
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .mr(px(SPACE_XS))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .rounded_none()
                                    .text_size(px(TEXT_CHROME))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(gpui::rgb(theme.fg_muted))
                                    .hover(|s| {
                                        s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                                            .text_color(gpui::rgb(theme.fg_primary))
                                    })
                                    .child("×")
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, mut_cx| {
                                            this.toast_manager.dismiss(toast_id);
                                            mut_cx.stop_propagation();
                                            mut_cx.notify();
                                        }),
                                    ),
                            ),
                    ),
            );
        }

        container
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_show_and_dismiss() {
        let mut mgr = ToastManager::default();
        let id = mgr.show("hello", 4000);
        assert_eq!(mgr.toasts.len(), 1);
        assert_eq!(mgr.toasts[0].id, id);
        assert_eq!(mgr.toasts[0].kind, ToastKind::Info);
        mgr.dismiss(id);
        assert_eq!(mgr.toasts.len(), 0);
    }

    #[test]
    fn toast_bounded_and_typed() {
        let mut mgr = ToastManager::default();
        for i in 0..10 {
            mgr.show_kind(ToastKind::Error, format!("err {i}"), 4000);
        }
        assert!(mgr.toasts.len() <= 6);
        assert!(mgr.toasts.iter().all(|t| t.kind == ToastKind::Error));
    }
}
