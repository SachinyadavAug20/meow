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
        .min_w_0()
        .w_full()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(
            // Scrollable preview viewport so long documents (and wide tables)
            // never get clipped at the right/bottom edge. `min_w_0` lets the
            // flex column shrink below its content so wrapped text stays inside
            // the window instead of expanding to its intrinsic unwrapped width.
            div()
                .id("md-preview-scroll")
                .overflow_y_scroll()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .w_full()
                .overflow_hidden()
                .px(px(32.0))
                .py(px(24.0))
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .max_w(px(780.0))
                        .mx_auto()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .children(doc.blocks.iter().enumerate().map(|(i, block)| {
                            render_block(view, window, cx, theme, block, base_dir, i)
                        })),
                ),
        )
}
