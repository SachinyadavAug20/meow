//! Confirmation dialog renderers for unsaved changes, Save-As, and external
//! file conflicts.

use crate::overlays_confirm::{modal_card_view, primary_btn, secondary_btn};
use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use gpui::{Background, Div, InteractiveElement, ParentElement, Styled, div, px};
use meow_engine::session::SessionOutcome;

fn dialog_header(title: &str, theme: &Theme) -> Div {
    div().flex().items_center().gap(px(8.0)).child(
        div()
            .text_size(px(16.0))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(gpui::rgb(theme.fg_primary))
            .child(title.to_string()),
    )
}

fn dialog_body(text: &str, theme: &Theme) -> Div {
    div()
        .px(px(SPACE_LG))
        .py(px(16.0))
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(14.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(text.to_string()),
        )
}

/// "Unsaved Changes" single-buffer dialog.
pub(crate) fn render_unsaved_single(
    _filename: &str,
    _rel_path: &Option<String>,
    _pending: meow_engine::session_dialog::PendingAction,
    _focused_btn: usize,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let title = "Unsaved Changes";
    let body = format!(
        "Do you want to save the changes you made to \"{}\"?",
        _filename
    );

    let header = dialog_header(title, theme);
    let body_div = dialog_body(&body, theme);

    let mut cancel_btn = secondary_btn(theme, "Cancel", "Esc");
    cancel_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, cx| {
            view.session.dialog_cancel();
            cx.notify();
        }));
    let mut dont_save_btn = secondary_btn(theme, "Don't Save", "d");
    dont_save_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, _cx| {
            if let Some(pending) = view.session.dialog_dont_save() {
                let mut outcome = SessionOutcome::default();
                view.session.execute_pending(pending, &mut outcome);
                if outcome.quit {
                    _cx.quit();
                }
            }
        }));
    let mut save_btn = primary_btn(theme, "Save", "Enter");
    save_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, _cx| {
            if let Some(pending) = view.session.dialog_save() {
                let mut outcome = SessionOutcome::default();
                view.session.execute_pending(pending, &mut outcome);
                if outcome.quit {
                    _cx.quit();
                }
            }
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
        .child(dont_save_btn)
        .child(save_btn);

    modal_card_view(cx, theme, header, body_div, footer)
}

/// "Unsaved Changes" multi-buffer dialog.
pub(crate) fn render_unsaved_multi(
    _buffers: &[(meow_core::BufferId, String, Option<String>)],
    _pending: meow_engine::session_dialog::PendingAction,
    _focused_btn: usize,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let count = _buffers.len();

    let header = dialog_header("Unsaved Changes", theme);
    let body_div = dialog_body(&format!("{} files have unsaved changes:", count), theme);

    let mut cancel_btn = secondary_btn(theme, "Cancel", "Esc");
    cancel_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, cx| {
            view.session.dialog_cancel();
            cx.notify();
        }));
    let mut dont_save_btn = secondary_btn(theme, "Discard All", "d");
    dont_save_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, _cx| {
            if let Some(pending) = view.session.dialog_dont_save() {
                let switch_root = match &pending {
                    meow_engine::session_dialog::PendingAction::SwitchWorkspace { root } => {
                        Some(root.clone())
                    }
                    _ => None,
                };
                let mut outcome = SessionOutcome::default();
                view.session.execute_pending(pending, &mut outcome);
                if let Some(root) = switch_root {
                    view.apply_workspace_root(&root, _cx);
                }
                if outcome.quit {
                    _cx.quit();
                }
            }
        }));
    let mut save_btn = primary_btn(theme, "Save All & Quit", "Enter");
    save_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, _cx| {
            if let Some(pending) = view.session.dialog_save() {
                let switch_root = match &pending {
                    meow_engine::session_dialog::PendingAction::SwitchWorkspace { root } => {
                        Some(root.clone())
                    }
                    _ => None,
                };
                let mut outcome = SessionOutcome::default();
                view.session.execute_pending(pending, &mut outcome);
                if let Some(root) = switch_root {
                    view.apply_workspace_root(&root, _cx);
                }
                if outcome.quit {
                    _cx.quit();
                }
            }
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
        .child(dont_save_btn)
        .child(save_btn);

    modal_card_view(cx, theme, header, body_div, footer)
}

/// External file-conflict dialog (dirty buffer + file changed on disk).
pub(crate) fn render_external_conflict(
    _filename: &str,
    _focused_btn: usize,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let header = dialog_header("File Changed on Disk", theme);
    let body_div = dialog_body(
        "File was changed on disk. What would you like to do?",
        theme,
    );

    let mut save_as_btn = secondary_btn(theme, "Save As...", "s");
    save_as_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, _cx| {
            if let Some(pending) = view.session.dialog_external_conflict_save_as() {
                view.session
                    .execute_pending(pending, &mut SessionOutcome::default());
            }
        }));
    let mut keep_btn = secondary_btn(theme, "Keep My Changes", "k");
    keep_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, _cx| {
            if let Some(pending) = view.session.dialog_external_conflict_keep() {
                view.session
                    .execute_pending(pending, &mut SessionOutcome::default());
            }
        }));
    let mut reload_btn = primary_btn(theme, "Reload from Disk", "r");
    reload_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, _cx| {
            if let Some(pending) = view.session.dialog_external_conflict_reload() {
                view.session
                    .execute_pending(pending, &mut SessionOutcome::default());
            }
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
        .child(save_as_btn)
        .child(keep_btn)
        .child(reload_btn);

    modal_card_view(cx, theme, header, body_div, footer)
}

/// Save-As text input dialog.
pub(crate) fn render_save_as(
    _input: &str,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let header = dialog_header("Save As", theme);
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
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .px(px(8.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(_input.to_string()),
        );

    let mut cancel_btn = secondary_btn(theme, "Cancel", "Esc");
    cancel_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, cx| {
            view.session.dialog_cancel();
            cx.notify();
        }));
    let mut save_btn = primary_btn(theme, "Save", "Enter");
    save_btn
        .interactivity()
        .on_click(cx.listener(move |view, _event, _window, cx| {
            let input = view.session.dialog_state.dialog.clone().and_then(|d| {
                if let meow_engine::session_dialog::ConfirmDialog::SaveAs { input, .. } = d {
                    Some(input)
                } else {
                    None
                }
            });
            if let Some(path_str) = input {
                let path = std::path::PathBuf::from(path_str);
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

    modal_card_view(cx, theme, header, body_div, footer)
}
