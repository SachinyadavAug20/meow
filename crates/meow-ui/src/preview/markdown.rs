use std::path::Path;

use gpui::StatefulInteractiveElement;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, Window, div,
    px, relative,
};
use meow_core::MarkdownBlock;
use meow_engine::syntax::Highlighter;

use crate::{
    preview::markdown_images::render_image_block,
    preview::markdown_render::{
        copy_button, highlight_code, render_spans, render_table_header, render_table_row,
    },
    preview::mermaid::render_mermaid,
    theme::Theme,
    view::EditorView,
};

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
                        .gap(px(16.0))
                        .w_full()
                        .max_w(px(820.0))
                        .mx_auto()
                        .children(doc.blocks.iter().enumerate().map(|(i, block)| {
                            render_block(view, window, cx, theme, block, base_dir, i)
                        })),
                ),
        )
}

/// Render a single block into a styled element.
fn render_block(
    view: &mut EditorView,
    window: &mut Window,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    block: &MarkdownBlock,
    base_dir: Option<&Path>,
    _index: usize,
) -> Div {
    match block {
        MarkdownBlock::Heading { level, spans } => {
            let size = match level {
                1 => px(26.0),
                2 => px(22.0),
                3 => px(19.0),
                4 => px(17.0),
                _ => px(15.0),
            };
            let mut el = div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .font_weight(FontWeight::BOLD)
                .text_size(size)
                .child(render_spans(theme, spans));
            if *level <= 2 {
                el = el
                    .border_b_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .pb(px(6.0));
            }
            el
        }
        MarkdownBlock::Paragraph { spans } => div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .text_size(px(14.0))
            .line_height(relative(1.5))
            .text_color(gpui::rgb(theme.fg_primary))
            .child(render_spans(theme, spans)),
        MarkdownBlock::CodeBlock { lang, code } => {
            let highlighter = Highlighter::default();
            let lang_label = if lang.is_empty() { "text" } else { lang };
            let mut el = div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded(gpui::px(6.0))
                .overflow_hidden()
                .child(
                    div()
                        .h(px(24.0))
                        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                        .flex()
                        .items_center()
                        .px(px(10.0))
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(format!(" {lang_label} "))
                        .child(div().flex_1())
                        .child(copy_button(cx, theme, code)),
                )
                .child(
                    div().px(px(10.0)).py(px(8.0)).overflow_hidden().child(
                        div()
                            .font_family(theme.code_font.clone())
                            .text_size(px(12.0))
                            .line_height(relative(1.45))
                            .child(highlight_code(&highlighter, lang, code, theme)),
                    ),
                );
            if lang == "mermaid" {
                el = el.child(render_mermaid(view, window, cx, theme, code, "mermaid"));
            }
            el
        }
        MarkdownBlock::Blockquote { blocks } => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .border_l_3()
            .border_color(gpui::rgb(theme.accent))
            .pl(px(10.0))
            .text_color(gpui::rgb(theme.fg_secondary))
            .italic()
            .children(
                blocks
                    .iter()
                    .enumerate()
                    .map(|(i, b)| render_block(view, window, cx, theme, b, base_dir, i)),
            ),
        MarkdownBlock::List { ordered, items } => {
            let mut el = div().flex().flex_col().gap(px(4.0));
            for (i, item) in items.iter().enumerate() {
                let marker = if *ordered {
                    format!("{}.", i + 1)
                } else {
                    "•".to_string()
                };
                let mut row = div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(px(8.0))
                    .text_size(px(13.0))
                    .text_color(gpui::rgb(theme.fg_primary));
                if let Some(checked) = item.checked {
                    let mut chk = div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .rounded(gpui::px(3.0))
                        .border_1()
                        .border_color(gpui::rgb(theme.border))
                        .bg(if checked {
                            Background::from(gpui::rgb(theme.accent))
                        } else {
                            Background::from(gpui::rgb(theme.background))
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(gpui::rgb(theme.background))
                        .cursor_pointer()
                        .child(if checked { "✓" } else { "" });
                    chk.interactivity()
                        .on_click(cx.listener(move |_, _, _, _cx| {}));
                    row = row.child(chk);
                } else {
                    row = row.child(
                        div()
                            .w(px(16.0))
                            .child(marker)
                            .text_color(gpui::rgb(theme.fg_muted)),
                    );
                }
                row = row.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .text_size(px(13.0))
                        .line_height(relative(1.5))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(render_spans(theme, &item.spans)),
                );
                el = el.child(row);
            }
            el
        }
        MarkdownBlock::Table { headers, rows } => {
            div().flex().flex_col().w_full().overflow_hidden().child(
                div()
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .rounded(gpui::px(6.0))
                    .overflow_hidden()
                    .child(render_table_header(theme, headers))
                    .child(
                        div().flex().flex_col().children(
                            rows.iter()
                                .enumerate()
                                .map(|(i, row)| render_table_row(theme, row, i)),
                        ),
                    ),
            )
        }
        MarkdownBlock::Image { alt, src } => {
            render_image_block(view, cx, theme, alt, src, base_dir)
        }
        MarkdownBlock::ThematicBreak => div()
            .h(px(1.0))
            .w_full()
            .bg(Background::from(gpui::rgb(theme.border_subtle)))
            .mt(px(8.0))
            .mb(px(8.0)),
    }
}
