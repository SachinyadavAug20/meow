//! List Markdown block rendering for Luna chat bubbles.
//!
//! Bullet and ordered lists with • / 1. / [x]/[ ] markers and inline span
//! rendering.

use crate::{preview::markdown_render::render_spans, theme::Theme};
use gpui::{Div, ParentElement, Styled, div, px, relative};

use super::message_markdown::ListItem;

/// Render a list block: crisp flex_col with • / 1. / [x]/[ ] prefix.
pub(crate) fn render_list(theme: &Theme, ordered: bool, items: &[ListItem], index: usize) -> Div {
    let mut el = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .mb(px(10.0));
    for (i, item) in items.iter().enumerate() {
        let marker = if ordered {
            format!("{}.", i + 1)
        } else {
            "•".to_string()
        };
        let marker_color = if item.checked.is_some() {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.fg_muted)
        };
        let mut row = div()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(6.0))
            .text_size(px(13.0))
            .line_height(relative(1.5))
            .text_color(gpui::rgb(theme.fg_primary));
        if let Some(checked) = item.checked {
            let chk = div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded_none()
                .border_1()
                .border_color(gpui::rgb(theme.border))
                .bg(if checked {
                    gpui::Background::from(gpui::rgb(theme.accent))
                } else {
                    gpui::Background::from(gpui::rgb(theme.background))
                })
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.background))
                .child(if checked { "✓" } else { "" });
            row = row.child(chk);
        } else {
            row = row.child(
                div()
                    .w(px(16.0))
                    .flex_shrink_0()
                    .pt(px(1.0))
                    .child(marker)
                    .text_color(marker_color),
            );
        }
        row = row.child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(13.0))
                .line_height(relative(1.5))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(render_spans(theme, &item.spans, index.wrapping_add(i))),
        );
        el = el.child(row);
    }
    el
}
