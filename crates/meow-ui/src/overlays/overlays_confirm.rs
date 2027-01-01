//! Confirmation dialogs for unsaved changes, Save-As, and external file
//! conflicts.
//!
//! Rendered as sharp 0px grid modals on top of the editor.

use crate::overlays::overlays_confirm_dialogs::{
    render_external_conflict, render_unsaved_multi, render_unsaved_single,
};
use crate::overlays::overlays_save_as::render_save_as;
use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use gpui::{Background, Div, ParentElement, Styled, div, px};
use meow_engine::session_dialog::ConfirmDialog;

/// Render the currently-open confirmation dialog (if any). Returns an empty
/// div when no dialog is open so it can be slotted straight into the view
/// tree.
pub fn render_confirm_dialog(
    dialog: Option<&ConfirmDialog>,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    viewport_w: f32,
    viewport_h: f32,
) -> Div {
    match dialog {
        Some(ConfirmDialog::UnsavedSingle {
            buffer_id: _,
            filename,
            rel_path,
            pending,
            focused_btn,
        }) => render_unsaved_single(
            filename,
            rel_path,
            pending.clone(),
            *focused_btn,
            theme,
            cx,
            viewport_w,
            viewport_h,
        ),
        Some(ConfirmDialog::UnsavedMulti {
            buffers,
            pending,
            focused_btn,
        }) => render_unsaved_multi(
            buffers,
            pending.clone(),
            *focused_btn,
            theme,
            cx,
            viewport_w,
            viewport_h,
        ),
        Some(ConfirmDialog::ExternalConflict {
            buffer_id: _,
            filename,
            focused_btn,
        }) => render_external_conflict(filename, *focused_btn, theme, cx, viewport_w, viewport_h),
        Some(ConfirmDialog::SaveAs { input, .. }) => {
            render_save_as(input, theme, cx, viewport_w, viewport_h)
        }
        None => div(),
    }
}

/// Shared modal shell: dim scrim + crisp card with rounded_none corners.
pub(crate) fn modal_card_view(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    header: Div,
    body: Div,
    footer: Div,
    viewport_w: f32,
    viewport_h: f32,
) -> Div {
    crate::modal_shell::modal_shell(
        cx,
        crate::modal_shell::modal_card(theme, false, viewport_w, viewport_h)
            .child(header)
            .child(body)
            .child(footer),
        |view, cx| {
            view.session.dialog_cancel();
            cx.notify();
        },
    )
}

/// Primary action button (Save / Save All / Reload).
pub(crate) fn primary_btn(theme: &Theme, label: &str, _key: &str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(KEYCAP_PAD_X * 2.0))
        .py(px(8.0))
        .bg(Background::from(gpui::rgb(theme.accent)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.accent_fg()))
        .cursor_pointer()
        .child(label.to_string())
}

/// Secondary button (Don't Save / Discard All / Cancel).
pub(crate) fn secondary_btn(theme: &Theme, label: &str, _key: &str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(KEYCAP_PAD_X * 2.0))
        .py(px(8.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .cursor_pointer()
        .child(label.to_string())
}
