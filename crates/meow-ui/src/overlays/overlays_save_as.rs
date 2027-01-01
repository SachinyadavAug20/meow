//! Save-As confirmation dialog, split out of `overlays_confirm_dialogs.rs`
//! to stay under the 300 LOC cap.

use gpui::{Background, Div, InteractiveElement, ParentElement, Styled, div, px};
use std::path::PathBuf;

use crate::overlays::overlays_confirm::{primary_btn, secondary_btn};
use crate::theme::Theme;
use crate::tokens::{MODAL_FOOTER_H, SPACE_LG};
use crate::view::EditorView;
use meow_engine::session::SessionOutcome;

/// Render the Save-As confirmation dialog.
pub(crate) fn render_save_as(
    _input: &str,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    viewport_w: f32,
    viewport_h: f32,
) -> Div {
    let header = crate::overlays::overlays_confirm_dialogs::dialog_header("Save As", theme);
    let body_div = div()
        .px(px(SPACE_LG))
        .py(px(16.0))
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(14.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child("Save as:"),
        )
        .child(
            div()
                .mt(px(8.0))
                .flex()
                .items_center()
                .gap(px(2.0))
                .min_h(px(28.0))
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
                .border_1()
                .border_color(gpui::rgb(theme.accent))
                .rounded_none()
                .px(px(8.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(_input.to_string())
                .child(
                    div()
                        .w(px(2.0))
                        .h(px(14.0))
                        .flex_shrink_0()
                        .rounded_none()
                        .bg(Background::from(gpui::rgb(theme.accent))),
                ),
        );

    let mut cancel_btn = secondary_btn(theme, "Cancel", "Esc");
    cancel_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, cx| {
            cx.stop_propagation();
            view.session.dialog_cancel();
            cx.notify();
        }));
    let mut save_btn = primary_btn(theme, "Save", "Enter");
    save_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, cx| {
            cx.stop_propagation();
            let input = view.session.dialog_state.dialog.clone().and_then(|d| {
                if let meow_engine::session_dialog::ConfirmDialog::SaveAs { input, .. } = d {
                    Some(input)
                } else {
                    None
                }
            });
            if let Some(path_str) = input {
                let path = PathBuf::from(path_str);
                // dialog_save_as consumes the dialog with .take() — do NOT
                // call dialog_cancel() first or the dialog is already gone.
                if let Some(pending) = view.session.dialog_save_as(path) {
                    view.session
                        .execute_pending(pending, &mut SessionOutcome::default());
                }
            }
            cx.notify();
        }));

    let footer = div()
        .h(px(MODAL_FOOTER_H))
        .flex()
        .items_center()
        .justify_end()
        .gap(px(10.0))
        .px(px(SPACE_LG))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .child(cancel_btn)
        .child(save_btn);

    crate::overlays::overlays_confirm::modal_card_view(
        cx, theme, header, body_div, footer, viewport_w, viewport_h,
    )
}
