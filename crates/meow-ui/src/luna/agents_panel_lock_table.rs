//! Agents tab panel - lock table strip.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::AgentRole;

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
                    div()
                        .flex()
                        .items_center()
                        .px(px(SPACE_SM))
                        .py(px(SPACE_XS))
                        .rounded_none()
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.foreground))
                        .child(path.to_string_lossy().to_string())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(SPACE_XS))
                                .child(div().w(px(12.0)).h(px(12.0)).rounded_none().bg(
                                    gpui::Background::from(gpui::rgb(AgentRole::Ui.chip_color())),
                                ))
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(gpui::rgb(theme.fg_secondary))
                                        .child(format!("agent {holder}")),
                                ),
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
