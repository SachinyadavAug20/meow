//! Block-level Markdown preview UI rendering.
//!
//! Each block is a standalone `div().w_full().min_w_0()` inside a strict
//! `flex_col` reading column, so wrapped paragraphs always reserve their full
//! height and can never overlap the block above or below. Extracted from
//! `markdown_render.rs` to keep files under the 250 LOC target.

use crate::{
    preview::markdown_code_tables::{highlight_code, render_table_header, render_table_row},
    preview::markdown_images::render_image_block,
    preview::markdown_render::render_spans,
    preview::mermaid::render_mermaid,
    theme::Theme,
    view::EditorView,
};
use gpui::{
    Background, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px, relative,
};
use meow_core::MarkdownBlock;

/// Render a single Markdown block into a styled, standalone block div.
pub(crate) fn render_block(
    view: &mut EditorView,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    block: &MarkdownBlock,
    base_dir: Option<&std::path::Path>,
    block_index: usize,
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
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .mt(px(24.0))
                .mb(px(10.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .font_weight(FontWeight::BOLD)
                .text_size(size)
                .child(render_spans(theme, spans, block_index));
            if *level <= 2 {
                el = el
                    .border_b_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .pb(px(6.0));
            }
            el
        }
        MarkdownBlock::Paragraph { spans } => div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .mb(px(14.0))
            .text_size(px(14.0))
            .line_height(relative(1.55))
            .text_color(gpui::rgb(theme.fg_primary))
            .child(render_spans(theme, spans, block_index.wrapping_add(1))),
        MarkdownBlock::CodeBlock { lang, code } => {
            if code.trim().is_empty() {
                return div();
            }
            let lang_label = if lang.is_empty() { "text" } else { lang };

            // Mermaid blocks dispatch ONLY to the diagram renderer — never
            // dump the raw source above the diagram (users have Code/Split
            // modes to edit source; mermaid_error_card already shows raw
            // source on parse failure).
            if lang.trim().eq_ignore_ascii_case("mermaid") {
                return render_mermaid(view, window, cx, theme, code, "mermaid")
                    .w_full()
                    .min_w_0()
                    .mb(px(16.0));
            }

            let highlighter = meow_engine::syntax::Highlighter::default();
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .overflow_hidden()
                .mb(px(16.0))
                // Language label bar with proper horizontal/top padding so the
                // language name never touches the card border.
                .child(
                    div()
                        .px(px(14.0))
                        .pt(px(8.0))
                        .pb(px(4.0))
                        .border_b_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(lang_label.to_string()),
                )
                .child(
                    div()
                        .id(("md-code-scroll", block_index))
                        .w_full()
                        .min_w_0()
                        .overflow_x_scroll()
                        .px(px(14.0))
                        .py(px(10.0))
                        .font_family(theme.code_font.clone())
                        .text_size(px(12.0))
                        .line_height(relative(1.5))
                        .child(highlight_code(&highlighter, lang, code, theme)),
                )
        }
        MarkdownBlock::Blockquote { blocks } => {
            let inner: Vec<Div> = blocks
                .iter()
                .enumerate()
                .map(|(i, b)| render_block(view, window, cx, theme, b, base_dir, i))
                .collect();
            if inner.is_empty() {
                return div();
            }
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .border_l_3()
                .border_color(gpui::rgb(theme.accent))
                .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
                .pl(px(10.0))
                .mb(px(16.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .italic()
                .children(inner)
        }
        MarkdownBlock::List { ordered, items } => {
            let mut el = div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .mb(px(10.0));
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
                    .gap(px(6.0))
                    .text_size(px(14.0))
                    .line_height(relative(1.55))
                    .text_color(gpui::rgb(theme.fg_primary));
                if let Some(checked) = item.checked {
                    let mut chk = div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .rounded_none()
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
                            .flex_shrink_0()
                            .pt(px(1.0))
                            .child(marker)
                            .text_color(gpui::rgb(theme.fg_muted)),
                    );
                }
                // Single inline text body — no flex_col gap, so wrapped lines
                // stay tight with consistent line height (no giant vertical
                // gaps between wrapped lines of the same bullet item).
                row = row.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(14.0))
                        .line_height(relative(1.55))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(render_spans(
                            theme,
                            &item.spans,
                            block_index.wrapping_add(2).wrapping_add(i),
                        )),
                );
                el = el.child(row);
            }
            el
        }
        MarkdownBlock::Table { headers, rows } => div().w_full().min_w_0().mb(px(16.0)).child(
            div()
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .overflow_hidden()
                .child(render_table_header(theme, headers))
                .child(div().flex().flex_col().children(
                    rows.iter().enumerate().map(|(i, row)| {
                        render_table_row(theme, row, i, block_index.wrapping_add(3))
                    }),
                )),
        ),
        MarkdownBlock::Image { alt, src } => {
            render_image_block(view, cx, theme, alt, src, base_dir, block_index)
        }
        MarkdownBlock::ThematicBreak => div()
            .w_full()
            .min_w_0()
            .h(px(1.0))
            .my(px(16.0))
            .bg(Background::from(gpui::rgb(theme.border_subtle))),
    }
}
