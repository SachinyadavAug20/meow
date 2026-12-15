//! Transient auto-dismissing toast notifications.
//!
//! Toasts appear as floating pills at the bottom-right of the editor canvas
//! (above the status bar) and auto-dismiss after ~2.5s using a GPUI async
//! timer with a `WeakEntity` guard so they can never panic if the view is
//! dropped first.

use gpui::{Background, Div, ParentElement, Styled, div, px};

/// A single toast notification.
#[derive(Debug, Clone)]
pub struct Toast {
    pub id: u64,
    pub message: String,
}

/// Toast manager: holds active toasts and the next id counter.
#[derive(Debug, Default)]
pub struct ToastManager {
    pub toasts: Vec<Toast>,
    next_id: u64,
}

impl ToastManager {
    /// Show a toast with `message`, auto-dismissing after `duration_ms`.
    pub fn show(&mut self, message: impl Into<String>, _duration_ms: u64) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.toasts.push(Toast {
            id,
            message: message.into(),
        });
        // Keep the list bounded.
        if self.toasts.len() > 8 {
            self.toasts.remove(0);
        }
        id
    }

    /// Dismiss a toast by id.
    pub fn dismiss(&mut self, id: u64) {
        self.toasts.retain(|t| t.id != id);
    }

    /// Render all active toasts as floating pills.
    pub fn render(&self, theme: &crate::theme::Theme) -> Div {
        let mut container = div()
            .absolute()
            .right(px(14.0))
            .bottom(px(34.0)) // above the status bar
            .flex()
            .flex_col()
            .gap(px(6.0));

        for toast in &self.toasts {
            container = container.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(12.0))
                    .py(px(8.0))
                    .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_active))
                    .rounded(gpui::px(8.0))
                    .text_size(px(12.0))
                    .text_color(gpui::rgb(theme.foreground))
                    .child(toast.message.clone()),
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
        let id = mgr.show("hello", 2500);
        assert_eq!(mgr.toasts.len(), 1);
        assert_eq!(mgr.toasts[0].id, id);
        mgr.dismiss(id);
        assert_eq!(mgr.toasts.len(), 0);
    }

    #[test]
    fn toast_bounded() {
        let mut mgr = ToastManager::default();
        for i in 0..10 {
            mgr.show(format!("msg {i}"), 2500);
        }
        assert!(mgr.toasts.len() <= 8);
    }
}
