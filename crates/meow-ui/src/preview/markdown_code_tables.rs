//! Code-block syntax highlighting and Markdown table rendering.
//!
//! Extracted from `markdown_blocks_ui.rs` to keep every file under the 250 LOC
//! target.

use crate::{preview::markdown_render::render_spans, theme::Theme};
use gpui::prelude::FluentBuilder;
use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};
use meow_core::{Language, TokenKind, markdown_inline::parse_inline};
use meow_engine::syntax::Highlighter;

/// Syntax-highlight a code block line-by-line using the engine highlighter.
pub(crate) fn highlight_code(
    highlighter: &Highlighter,
    lang: &str,
    code: &str,
    theme: &Theme,
) -> Div {
    let language = Language::from_fence_tag(lang)
        .unwrap_or_else(|| Language::from_path(std::path::Path::new(&format!("x.{lang}"))));
    let mut el = div().flex().flex_col().gap(px(2.0));
    for line in code.split('\n') {
        let spans = highlighter.highlight_line(language, line);
        // `gap(px(0.0))` keeps every painted glyph flush against its neighbor so
        // punctuation (`-`, `/`, `.`) never gets an artificial horizontal gap.
        let mut row = div().flex().flex_row().gap(px(0.0));
        let mut last_byte = 0;
        for span in &spans {
            let start = meow_core::utf8::clamp_char_boundary(line, span.start_byte);
            let end = meow_core::utf8::clamp_char_boundary(line, span.end_byte);
            if start > last_byte {
                row = row.child(
                    div()
                        .text_size(px(12.0))
                        .font_family(theme.code_font.clone())
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(line[last_byte..start].to_string()),
                );
            }
            if end > start {
                row = row.child(
                    div()
                        .text_size(px(12.0))
                        .font_family(theme.code_font.clone())
                        .text_color(gpui::rgb(Highlighter::color_for(span.kind)))
                        .when(span.kind == TokenKind::Comment, |this| this.italic())
                        .child(line[start..end].to_string()),
                );
            }
            last_byte = end;
        }
        if last_byte < line.len() {
            row = row.child(
                div()
                    .text_size(px(12.0))
                    .font_family(theme.code_font.clone())
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(line[last_byte..].to_string()),
            );
        }
        el = el.child(row);
    }
    el
}

pub(crate) fn render_table_header(theme: &Theme, headers: &[String]) -> Div {
    let mut el = div()
        .flex()
        .flex_row()
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::rgb(theme.fg_secondary));
    for h in headers {
        el = el.child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .px(px(12.0))
                .py(px(7.0))
                .border_r_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(h.clone()),
        );
    }
    el
}

pub(crate) fn render_table_row(theme: &Theme, row: &[String], index: usize, id_seed: usize) -> Div {
    let zebra = index % 2 == 1;
    let mut el = div()
        .flex()
        .flex_row()
        .when(zebra, |this| {
            this.bg(Background::from(gpui::rgb(theme.bg_hover)))
        })
        .text_size(px(13.0))
        .text_color(gpui::rgb(theme.fg_primary));
    for (cell_i, cell) in row.iter().enumerate() {
        el = el.child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .px(px(12.0))
                .py(px(7.0))
                .border_r_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(render_spans(
                    theme,
                    &parse_inline(cell),
                    id_seed.wrapping_add(cell_i),
                )),
        );
    }
    el
}
