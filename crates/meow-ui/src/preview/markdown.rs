use std::path::Path;

use gpui::{
    Background, Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, px,
};

use crate::{preview::markdown_blocks_ui::render_block, theme::Theme, view::EditorView};

/// Render a Markdown buffer's rich preview (or the preview half of Split mode).
/// Content is laid out in a centered, fixed-width reading column so paragraphs
/// never collapse to a sliver (the old `min_w_0` + `mx_auto` inside
/// `overflow_y_scroll` shrank the column to ~10px and wrapped headings one
/// letter per line). The column width is derived from the available viewport
/// width and clamped so text never overflows the right edge.
#[allow(clippy::too_many_arguments)]
pub fn render_markdown_preview(
    view: &mut EditorView,
    window: &mut Window,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    _path: Option<&std::path::Path>,
    doc: &meow_core::MarkdownDoc,
    base_dir: Option<&Path>,
    avail_w: f32,
) -> Div {
    // Explicit, non-shrinkable column width: wide enough to read, narrow enough
    // to stay comfortable, and clamped so it always fits inside the viewport.
    let col_w = (avail_w - 64.0).clamp(320.0, 780.0);
    let children: Vec<Div> = doc
        .blocks
        .iter()
        .enumerate()
        .map(|(i, block)| render_block(view, window, cx, theme, block, base_dir, i))
        .collect();

    // Scroll handle for the preview viewport (persisted on `EditorView`, reset
    // to top on buffer switch). Cloned here so the builder can hold a shared
    // reference while other arguments mutably borrow `view`.
    let preview_scroll = view.preview_scroll_handle.clone();
    // Outer surface panel.
    div()
        .flex_1()
        .min_h_0()
        .w_full()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(
            // Scrollable preview viewport.
            div()
                .id("md-preview-scroll")
                .overflow_y_scroll()
                .track_scroll(&preview_scroll)
                .flex_1()
                .min_h_0()
                .w_full()
                .child(
                    // Full-width centering wrapper: the explicit-width column
                    // sits centered inside it, never shrinking below `col_w`
                    // and never overflowing the scroll container's right edge.
                    div()
                        .w_full()
                        .flex()
                        .justify_center()
                        .px(px(32.0))
                        .py(px(28.0))
                        .child(
                            div()
                                .w(px(col_w))
                                .flex_shrink_0()
                                .flex()
                                .flex_col()
                                .gap(px(14.0))
                                .pb(px(96.0))
                                .children(children),
                        ),
                ),
        )
}
