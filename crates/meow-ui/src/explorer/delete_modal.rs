#![allow(dead_code)]
//! Explorer safe-delete confirmation modal.
//!
//! Triggered from the context menu (`Delete`) or the `d` key. Renders a crisp
//! `0px`-corner, `1px`-bordered modal layered on `FocusStack` naming the exact
//! file/folder being deleted, with `Cancel` (default) and `Delete`
//! (`theme.error` accent) actions. Never performs silent destructive deletes.

#[allow(dead_code)]
use crate::{
    focus_stack::UiLayer,
    modal_shell::{modal_card, modal_shell},
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};
use std::path::PathBuf;

/// Which delete-confirmation button is focused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DeleteConfirmBtn {
    #[default]
    Cancel,
    Delete,
}

/// Open delete-confirmation state: the exact file/folder being deleted.
#[derive(Clone)]
pub struct DeleteConfirm {
    /// Path of the entry being deleted.
    pub path: PathBuf,
    /// `true` when the target is a directory (removed recursively).
    pub is_dir: bool,
    /// Which button currently has focus.
    pub focused: DeleteConfirmBtn,
}

impl EditorView {
    /// Open the delete confirmation modal for `path`, pushing a dialog layer
    /// onto `FocusStack` so `Esc` dismisses it.
    pub(crate) fn open_delete_confirm(
        &mut self,
        path: PathBuf,
        is_dir: bool,
        cx: &mut Context<Self>,
    ) {
        self.explorer_panel.delete_confirm = Some(DeleteConfirm {
            path,
            is_dir,
            focused: DeleteConfirmBtn::Cancel,
        });
        self.focus_stack.push(UiLayer::Dialog(
            crate::focus_stack::DialogKind::DeleteConfirm,
        ));
        cx.notify();
    }

    /// Dismiss the delete confirmation modal without deleting anything.
    pub(crate) fn cancel_delete_confirm(&mut self, cx: &mut Context<Self>) {
        self.explorer_panel.delete_confirm = None;
        self.focus_stack.pop();
        cx.notify();
    }

    /// Perform the confirmed delete, refresh the tree, and close the modal.
    pub(crate) fn execute_delete_confirm(&mut self, cx: &mut Context<Self>) {
        let Some(confirm) = self.explorer_panel.delete_confirm.take() else {
            return;
        };
        let path = confirm.path;
        let is_dir = confirm.is_dir;
        let label = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&path.to_string_lossy())
            .to_string();

        match meow_engine::explorer_cmd::delete_explorer_entry(&path, is_dir) {
            Ok(()) => {
                self.session.workspace.build_file_tree();
                if let Some(e) = &mut self.session.explorer {
                    e.refresh();
                }
                self.focus_stack.pop();
                self.session.workspace.set_status(if is_dir {
                    format!("Deleted folder: {label}")
                } else {
                    format!("Deleted file: {label}")
                });
                self.push_toast(
                    crate::toast::ToastKind::Info,
                    format!("Deleted {label}"),
                    cx,
                );
            }
            Err(e) => {
                // Put the confirmation back so the user can retry or cancel.
                self.explorer_panel.delete_confirm = Some(DeleteConfirm {
                    path,
                    is_dir,
                    focused: DeleteConfirmBtn::Cancel,
                });
                let msg = format!("Delete failed: {e}");
                self.session.workspace.set_status(msg.clone());
                self.push_toast(crate::toast::ToastKind::Error, msg, cx);
            }
        }
        cx.notify();
    }
}

/// Render the delete confirmation modal as a crisp card layered over the
/// editor. Returns an empty div when no confirmation is open.
pub(crate) fn render_delete_confirm_modal(
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    confirm: &DeleteConfirm,
    viewport_w: f32,
    viewport_h: f32,
) -> Div {
    let is_dir = confirm.is_dir;
    let label = confirm
        .path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&confirm.path.to_string_lossy())
        .to_string();
    let noun = if is_dir { "folder" } else { "file" };
    let focused_delete = confirm.focused == DeleteConfirmBtn::Delete;

    let delete_btn = div()
        .h(px(24.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD * 2.0))
        .text_size(px(TEXT_CHROME))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::rgb(theme.accent_fg()))
        .bg(if focused_delete {
            Background::from(gpui::rgb(theme.error))
        } else {
            Background::from(gpui::rgb(theme.error)).opacity(0.9)
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .child("Delete")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.execute_delete_confirm(mut_cx);
            }),
        );

    let cancel_btn = div()
        .h(px(24.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD * 2.0))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(if focused_delete {
            Background::from(gpui::rgb(theme.bg_panel))
        } else {
            Background::from(gpui::rgb(theme.bg_elevated))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .child("Cancel")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.cancel_delete_confirm(mut_cx);
            }),
        );

    let body = div()
        .px(px(SPACE_MD * 2.0))
        .py(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .child(format!("Delete the {noun} \"{label}\"?"))
        .child(
            div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(if is_dir {
                    "This will remove the folder and everything inside it."
                } else {
                    "This cannot be undone."
                }),
        );

    modal_shell(
        cx,
        modal_card(theme, false, viewport_w, viewport_h)
            .child(
                div()
                    .h(px(crate::tokens::MODAL_HEADER_H))
                    .flex()
                    .items_center()
                    .px(px(SPACE_MD * 2.0))
                    .border_b_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .text_size(px(TEXT_CHROME))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child("Delete"),
            )
            .child(body)
            .child(
                div()
                    .flex()
                    .flex_row_reverse()
                    .gap(px(SPACE_MD))
                    .px(px(SPACE_MD * 2.0))
                    .py(px(SPACE_MD))
                    .bg(Background::from(gpui::rgb(theme.bg_panel)))
                    .border_t_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .child(delete_btn)
                    .child(cancel_btn),
            ),
        |view, mut_cx| {
            view.cancel_delete_confirm(mut_cx);
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_confirm_default_focus_is_cancel() {
        assert_eq!(DeleteConfirmBtn::default(), DeleteConfirmBtn::Cancel);
    }

    #[test]
    fn delete_confirm_state_transition() {
        let path = PathBuf::from("src/foo.rs");
        let mut confirm = DeleteConfirm {
            path: path.clone(),
            is_dir: false,
            focused: DeleteConfirmBtn::Cancel,
        };
        assert_eq!(confirm.focused, DeleteConfirmBtn::Cancel);
        assert!(!confirm.is_dir);
        assert_eq!(confirm.path, path);

        // Move focus to the destructive action.
        confirm.focused = DeleteConfirmBtn::Delete;
        assert_eq!(confirm.focused, DeleteConfirmBtn::Delete);

        // Cancel returns focus to the safe default.
        confirm.focused = DeleteConfirmBtn::Cancel;
        assert_eq!(confirm.focused, DeleteConfirmBtn::Cancel);

        // Directory variant.
        let dir_confirm = DeleteConfirm {
            path: PathBuf::from("src/folder"),
            is_dir: true,
            focused: DeleteConfirmBtn::Cancel,
        };
        assert!(dir_confirm.is_dir);
    }
}
