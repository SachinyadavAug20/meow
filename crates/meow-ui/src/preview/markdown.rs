use std::path::Path;

use gpui::{
    Background, Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, px,
};

use crate::{preview::markdown_blocks_ui::render_block, theme::Theme, view::EditorView};

/// Render a Markdown buffer's rich preview (or the preview half of Split mode).
/// Content is laid out in a centered reading column respecting the active
/// `Theme` (works in all 10 Dark & Light themes).
pub fn render_markdown_preview(
    view: &mut EditorView,
    window: &mut Window,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    _path: Option<&std::path::Path>,
    doc: &meow_core::MarkdownDoc,
    base_dir: Option<&Path>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(
            // Scrollable preview viewport so long documents (and wide tables)
            // never get clipped at the right/bottom edge.
            div()
                .id("md-preview")
                .overflow_y_scroll()
                .flex_1()
                .min_h_0()
                .child(
                    div()
                        .px(px(28.0))
                        .py(px(20.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .w_full()
                        .max_w(px(820.0))
                        .mx_auto()
                        .children(doc.blocks.iter().enumerate().map(|(i, block)| {
                            render_block(view, window, cx, theme, block, base_dir, i)
                        })),
                ),
        )
}
