//! Table Markdown block rendering for Luna chat bubbles.
//!
//! Crisp `0px` bordered grids with horizontal scroll for wide tables. Every
//! header and cell text is parsed through [`meow_core::markdown_inline::parse_inline`]
//! and rendered with [`crate::preview::markdown_render::render_spans`] so
//! `**bold**` and `` `code` `` render formatted instead of raw literal text.
//! Columns use `.flex_1().min_w_0()` so text wraps inside the dock width and
//! never clips off the right edge.

use crate::{preview::markdown_render::render_spans, theme::Theme, tokens::*};
use gpui::{
    Background, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use meow_core::markdown_inline::parse_inline;

/// Render a table block: crisp `0px` bordered grid wrapped in horizontal scroll.
pub(crate) fn render_table(
    theme: &Theme,
    headers: &[String],
    rows: &[Vec<String>],
    index: usize,
) -> Div {
    let _ = index;
    div().w_full().min_w_0().mb(px(12.0)).child(
        div().id(("table-scroll", index)).overflow_x_scroll().child(
            div()
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .overflow_hidden()
                .child(render_table_header(theme, headers, index))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .children(rows.iter().enumerate().map(|(i, row)| {
                            render_table_row(theme, row, i, index.wrapping_add(i + 1))
                        })),
                ),
        ),
    )
}

/// Render a table header row.
fn render_table_header(theme: &Theme, headers: &[String], index: usize) -> Div {
    let _ = index;
    div()
        .flex()
        .flex_row()
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .children(
            headers
                .iter()
                .enumerate()
                .map(|(i, h)| render_table_cell(theme, h, true, index.wrapping_add(i))),
        )
}

/// Render a table row.
fn render_table_row(theme: &Theme, row: &[String], row_index: usize, index: usize) -> Div {
    let is_alt = row_index % 2 == 1;
    div()
        .flex()
        .flex_row()
        .bg(if is_alt {
            Background::from(gpui::rgb(theme.bg_panel))
        } else {
            Background::from(gpui::rgb(theme.background))
        })
        .children(
            row.iter()
                .enumerate()
                .map(|(i, cell)| render_table_cell(theme, cell, false, index.wrapping_add(i))),
        )
}

/// Render a single table cell: inline markdown spans inside a wrapping column.
fn render_table_cell(theme: &Theme, text: &str, is_header: bool, index: usize) -> Div {
    let _ = index;
    div()
        .flex_1()
        .min_w_0()
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .text_size(if is_header { px(TEXT_MICRO) } else { px(13.0) })
        .font_weight(if is_header {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(if is_header {
            gpui::rgb(theme.fg_primary)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(render_spans(theme, &parse_inline(text), index))
}
