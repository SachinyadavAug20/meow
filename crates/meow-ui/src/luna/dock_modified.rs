//! Luna session modified-files strip.
//!
//! Renders a compact single-row strip above the dock footer listing files
//! modified by Luna in the current session, each as a clickable chip that
//! opens/switches to that file in the editor. Sharp `0px` grid throughout.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, SharedString, Styled, div, px};

use crate::luna::composer_context::drain_and_reload_modified_files;
use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;

/// Render the modified-files strip. Returns an empty div when no files have
/// been modified by Luna this session.
pub fn render_modified_session_files(
    cx: &mut gpui::Context<EditorView>,
    view: &mut EditorView,
    theme: &Theme,
) -> Div {
    let files = view.luna.modified_session_files();
    if files.is_empty() {
        return div();
    }

    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(10.0))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child("Edited:")
        .child(div().flex_1())
        .children(files.into_iter().map(|path| {
            let label = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            let path_clone = path.clone();
            let chip = div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_XS))
                .py(px(0.0))
                .h(px(20.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .cursor_pointer()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(SharedString::from(label.clone()))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.open_file(path_clone.clone(), mut_cx);
                        mut_cx.notify();
                    }),
                );

            // Per-file revert chip: "↩" button that undoes this edit.
            let revert = div()
                .w(px(16.0))
                .h(px(16.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .rounded_none()
                .text_size(px(9.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("↩")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        let _ = this.luna.undo_last_edit().map(|p| {
                            this.luna.modified_files.push(p);
                        });
                        drain_and_reload_modified_files(this, mut_cx);
                        mut_cx.notify();
                    }),
                );

            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .child(chip)
                .child(revert)
        }))
}
