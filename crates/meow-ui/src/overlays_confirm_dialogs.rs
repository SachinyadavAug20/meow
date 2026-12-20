//! Confirmation dialog renderers for unsaved changes, Save-As, and external
//! file conflicts.
//!
//! Each dialog is rendered as a sharp 0px grid modal on top of the editor.

use gpui::{
    Background, Div, ParentElement, Styled, div, px,
};
use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use crate::overlays_confirm::{modal_card_view, primary_btn, secondary_btn};

/// "Unsaved Changes" single-buffer dialog.
pub(crate) fn render_unsaved_single(
    filename: &str,
    _rel_path: &Option<String>,
    pending: meow_engine::session_dialog::PendingAction,
    focused_btn: usize,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let _ = (pending, focused_btn);
    let title = "Unsaved Changes";
    let body = format!("Do you want to save the changes you made to \"{}\"?", filename);

    let header = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(gpui::rgb(theme.fg_primary))
                .child(title),
        );

    let body_div = div()
        .px(px(SPACE_LG))
        .py(px(16.0))
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(14.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(body),
        );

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
        .child(secondary_btn(theme, "Cancel", "Esc"))
        .child(secondary_btn(theme, "Don't Save", "d"))
        .child(primary_btn(theme, "Save", "Enter"));

    modal_card_view(cx, theme, header, body_div, footer)
}

/// "Unsaved Changes" multi-buffer dialog.
pub(crate) fn render_unsaved_multi(
    buffers: &[(meow_core::BufferId, String, Option<String>)],
    pending: meow_engine::session_dialog::PendingAction,
    focused_btn: usize,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let _ = (pending, focused_btn);
    let count = buffers.len();

    let header = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(gpui::rgb(theme.fg_primary))
                .child("Unsaved Changes"),
        );

    let list = div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .px(px(SPACE_LG))
        .py(px(8.0))
        .min_w_0()
        .children(
            buffers.iter().map(|(_, name, rel)| {
                let rel = rel.as_deref().unwrap_or("");
                let label = if rel.is_empty() {
                    name.clone()
                } else {
                    format!("{} ({})", name, rel)
                };
                div()
                    .text_size(px(13.0))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .child(label)
            }),
        );

    let body_div = div()
        .px(px(SPACE_LG))
        .child(
            div()
                .text_size(px(14.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(format!("{} files have unsaved changes:", count)),
        )
        .child(list);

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
        .child(secondary_btn(theme, "Cancel", "Esc"))
        .child(secondary_btn(theme, "Discard All", "d"))
        .child(primary_btn(theme, "Save All & Quit", "Enter"));

    modal_card_view(cx, theme, header, body_div, footer)
}

/// External file-conflict dialog (dirty buffer + file changed on disk).
pub(crate) fn render_external_conflict(
    filename: &str,
    _focused_btn: usize,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let _ = (filename, _focused_btn);
    let header = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(gpui::rgb(theme.fg_primary))
                .child("File Changed on Disk"),
        );

    let body_div = div()
        .px(px(SPACE_LG))
        .py(px(16.0))
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(14.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child("File was changed on disk. What would you like to do?"),
        );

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
        .child(secondary_btn(theme, "Save As...", "s"))
        .child(secondary_btn(theme, "Keep My Changes", "k"))
        .child(primary_btn(theme, "Reload from Disk", "r"));

    modal_card_view(cx, theme, header, body_div, footer)
}

/// Save-As text input dialog.
pub(crate) fn render_save_as(
    input: &str,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let _ = input;
    let header = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(gpui::rgb(theme.fg_primary))
                .child("Save As"),
        );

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
                .child(input.to_string()),
            );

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
        .child(secondary_btn(theme, "Cancel", "Esc"))
        .child(primary_btn(theme, "Save", "Enter"));

    modal_card_view(cx, theme, header, body_div, footer)
}
