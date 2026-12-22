//! Agents tab panel - lock table strip.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, ParentElement, SharedString, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};

/// Live lock table strip.
pub(crate) fn render_lock_table(
    _cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &mut EditorView,
) -> Div {
    let table = view.luna_coordinator.lock_table();
    let guard = table.lock().unwrap();

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_MD))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child(
            div()
                .text_size(px(12.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("Live Lock Table"),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .children(guard.iter().map(|(path, entry)| {
                    let holder = entry.write_holder.unwrap_or(0);
                    let path_str = path.to_string_lossy().to_string();
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .px(px(SPACE_SM))
                        .py(px(SPACE_XS))
                        .rounded_none()
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        // Left: truncated file path.
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_size(px(11.0))
                                .text_color(gpui::rgb(theme.foreground))
                                .child(SharedString::from(path_str.clone())),
                        )
                        // Right: subtle outlined lock badge (not a solid mint square).
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap(px(SPACE_XS))
                                .px(px(SPACE_XS))
                                .py(px(0.0))
                                .h(px(16.0))
                                .rounded_none()
                                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                                .border_1()
                                .border_color(gpui::rgb(theme.accent))
                                .text_size(px(9.0))
                                .text_color(gpui::rgb(theme.accent))
                                .child(SharedString::from(format!("LOCK · agent {holder}"))),
                        )
                })),
        )
        .child(if guard.is_empty() {
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("No active locks")
        } else {
            div()
        })
}
