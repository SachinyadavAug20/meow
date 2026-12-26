//! Ctrl+K inline quick-edit bar.
//!
//! A top-centered, sharp `0px` floating bar that appears when the user presses
//! `Ctrl+K`. The user types an edit instruction there; pressing Enter (or Run)
//! snapshots the active selection as a `Sel` context pill, opens the Luna dock
//! in Controlled chat mode, and dispatches the instruction live via
//! `send_luna_message`.
//!
//! Zero decorative animations. Sharp `0px` grid throughout.

use gpui::{Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};

/// Render the Ctrl+K inline quick-edit bar. Returns an empty `div()` when
/// closed.
pub(crate) fn render_inline_edit_bar(
    view: &EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.luna_ui.inline_edit_open {
        return div();
    }

    let instruction = &view.luna_ui.inline_edit_input;
    let blink_on = view.luna_ui.composer_blink_on;
    let target = inline_edit_target(view);
    let caret = div()
        .w(px(2.0))
        .h(px(14.0))
        .flex_shrink_0()
        .rounded_none()
        .bg(if blink_on {
            gpui::Background::from(gpui::rgb(theme.accent))
        } else {
            gpui::Background::from(gpui::transparent_black())
        });

    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .items_center()
        .pt(px(10.0))
        .child(
            div()
                .w(px(520.0))
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_active))
                .rounded_none()
                .p(px(SPACE_SM))
                // Header micro-row: title + target badge.
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(SPACE_XS))
                        .text_size(px(TEXT_MICRO))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(SPACE_XS))
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .child("Inline Edit (Luna)"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(SPACE_XS))
                                .text_size(px(TEXT_MICRO))
                                .text_color(gpui::rgb(theme.fg_muted))
                                .child(target),
                        ),
                )
                // Input row: editable instruction text + primary Run button.
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_strong))
                        .rounded_none()
                        .px(px(SPACE_SM))
                        .py(px(SPACE_XS))
                        .child(if instruction.is_empty() {
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(2.0))
                                .text_size(px(TEXT_UI))
                                .text_color(gpui::rgb(theme.fg_muted))
                                .child(caret)
                                .child("Describe the edit for this selection…")
                        } else {
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(2.0))
                                .text_size(px(TEXT_UI))
                                .text_color(gpui::rgb(theme.fg_primary))
                                .child(instruction.clone())
                                .child(caret)
                        })
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .rounded_none()
                                .px(px(SPACE_MD))
                                .py(px(SPACE_XS))
                                .text_size(px(TEXT_UI))
                                .text_color(gpui::rgb(theme.accent_fg()))
                                .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                                .border_1()
                                .border_color(gpui::rgb(theme.border_subtle))
                                .child("Run")
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        mut_cx.stop_propagation();
                                        let instruction =
                                            this.luna_ui.inline_edit_input.trim().to_string();
                                        if !instruction.is_empty() {
                                            crate::view_inline_edit::submit_inline_edit(
                                                this,
                                                mut_cx,
                                                instruction,
                                            );
                                        }
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_MICRO))
                                .text_color(gpui::rgb(theme.fg_muted))
                                .child("Esc to close"),
                        ),
                ),
        )
}

/// Target badge text: `{filename}:{start}-{end}` for the active buffer, or
/// `<buffer>` when no file is open.
fn inline_edit_target(view: &EditorView) -> String {
    let active_buf = view.session.workspace.active_buffer();
    let name = active_buf
        .and_then(|b| b.path.as_ref())
        .and_then(|p| p.file_name().and_then(|n| n.to_str()))
        .unwrap_or("<buffer>");
    let range = if let Some((start, end)) = view.session.vim.visual_range {
        format!(":{}-{}", start + 1, end + 1)
    } else {
        let line = active_buf.map(|b| b.cursor.line).unwrap_or(0);
        format!(":{}", line.saturating_add(1))
    };
    format!("{name}{range}")
}
