//! Inline live tree filter input for the File Explorer.
//!
//! Typing filters visible tree entries live (preserving parent folders of
//! matching files). `Esc` clears the filter; a `×` clear button clears it on
//! click.

use crate::{
    theme::Theme,
    tokens::{ICON_SM, SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};

/// Inline filter text + focus flag for the explorer tree filter.
#[derive(Clone, Default)]
pub struct FilterState {
    pub text: String,
    pub focused: bool,
}

impl FilterState {
    pub fn new() -> Self {
        Self::default()
    }
}

impl EditorView {
    /// Render the inline explorer tree filter input.
    ///
    /// Sharp `0px` corners, `1px` border, `theme.*` tokens, clear `×` button,
    /// and `Esc`-to-clear handling.
    pub(crate) fn render_explorer_filter(
        theme: &Theme,
        cx: &mut Context<Self>,
        state: &FilterState,
    ) -> Div {
        let filter_text = state.text.clone();

        div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(SPACE_MD))
            .px(px(SPACE_MD))
            .py(px(3.0))
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_b_1()
            .border_color(if state.focused {
                gpui::rgb(theme.border_active)
            } else {
                gpui::rgb(theme.border_subtle)
            })
            .rounded_none()
            .child(
                div()
                    .flex_shrink_0()
                    .w(px(ICON_SM))
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child("🔍"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(if filter_text.is_empty() {
                        "Filter files…".to_string()
                    } else {
                        filter_text.clone()
                    }),
            )
            .child(if !filter_text.is_empty() {
                // Clear `×` button.
                div()
                    .w(px(18.0))
                    .h(px(18.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_none()
                    .cursor_pointer()
                    .bg(Background::from(gpui::rgb(theme.bg_hover)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .child("×")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            if let Some(e) = this.session.explorer.as_mut() {
                                e.set_filter(String::new());
                            }
                            this.explorer_panel.filter.text.clear();
                            this.explorer_panel.filter.focused = false;
                            mut_cx.stop_propagation();
                            mut_cx.notify();
                        }),
                    )
            } else {
                div()
            })
    }
}
