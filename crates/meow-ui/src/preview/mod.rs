pub mod binary;
pub mod binary_dump;
pub mod image;
pub mod image_helpers;
pub mod markdown;
pub mod markdown_blocks_ui;
pub mod markdown_code_tables;
pub mod markdown_images;
pub mod markdown_render;
pub mod mermaid;
pub mod mermaid_class;
pub mod mermaid_flowchart;
pub mod mermaid_parse;
pub mod mermaid_parse_class;
pub mod mermaid_parse_flowchart;
pub mod mermaid_parse_sequence;
pub mod mermaid_sequence;
pub mod pdf;
pub mod state;

use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};
pub use state::{BgMode, PreviewState};

/// A reusable, zero-panic error card shown inside a preview viewport when a
/// buffer cannot be rendered (corrupt image, invalid Mermaid, unparseable
/// Markdown, missing PDF tooling, etc.).
///
/// Styled in the active theme: `bg_panel` surface, `1px` `border_subtle`
/// border, an accent-tinted title badge, a clear detail line, and a note that
/// `Code` mode remains editable so the user can still view/raw-edit the
/// source. Never panics and never calls `unwrap`/`expect`.
pub(crate) fn render_preview_error(theme: &crate::theme::Theme, title: &str, detail: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .flex_1()
                .min_h_0()
                .gap(px(12.0))
                .px(px(18.0))
                .py(px(18.0))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded(gpui::px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .bg(Background::from(gpui::rgb(theme.accent)))
                        .rounded(gpui::px(4.0))
                        .px(px(8.0))
                        .py(px(2.0))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(gpui::rgb(theme.background))
                        .child("preview error"),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(detail.to_string()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Switch to [Code] mode to view or edit the raw source."),
                ),
        )
}

const PREVIEW_TOOLBAR_H: f32 = 34.0;

pub fn preview_toolbar_height() -> f32 {
    PREVIEW_TOOLBAR_H
}
