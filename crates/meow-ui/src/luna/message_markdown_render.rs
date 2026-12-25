//! Simple Markdown block rendering for Luna chat bubbles.
//!
//! Headings, paragraphs, blockquotes, images, and thematic breaks — all with
//! `0px` sharp corners and `theme.*` tokens.

use crate::{preview::markdown_render::render_spans, theme::Theme, tokens::*, view::EditorView};
use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};
use meow_core::MarkdownSpan;

use super::message_markdown::ChatBlock;

/// Render a `ChatBlock` into a styled, standalone block div.
///
/// `msg_idx` is the message's position in the session history and `index` is
/// the block's position within that message. The composite seed
/// (`msg_idx * 100_000 + index`) makes every `InteractiveText`/element ID
/// unique across messages so line 0 of different messages never collide.
pub(crate) fn render_block(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    block: &ChatBlock,
    msg_idx: usize,
    index: usize,
) -> Div {
    let seed = msg_idx.saturating_mul(100_000).saturating_add(index);
    match block {
        ChatBlock::Heading { level, spans } => render_heading(theme, spans, *level, seed),
        ChatBlock::Paragraph { spans } => render_paragraph(theme, spans, seed),
        ChatBlock::CodeBlock { lang, code } => {
            crate::luna::message_markdown_code::render_code_block(cx, theme, lang, code, seed)
        }
        ChatBlock::Blockquote { blocks } => render_blockquote(cx, theme, blocks, msg_idx, seed),
        ChatBlock::List { ordered, items } => {
            crate::luna::message_markdown_lists::render_list(theme, *ordered, items, seed)
        }
        ChatBlock::Table { headers, rows } => {
            crate::luna::message_markdown_tables::render_table(theme, headers, rows, seed)
        }
        ChatBlock::Image { alt, src } => render_image(theme, alt, src, seed),
        ChatBlock::ThematicBreak => render_thematic_break(theme, seed),
    }
}

/// Render a heading block.
fn render_heading(theme: &Theme, spans: &[MarkdownSpan], level: u8, index: usize) -> Div {
    let size = match level {
        1 => px(15.0),
        2 => px(14.0),
        _ => px(13.0),
    };
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .mt(if level <= 2 { px(12.0) } else { px(8.0) })
        .mb(px(6.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .font_weight(FontWeight::SEMIBOLD)
        .font_family(theme.ui_font.clone())
        .text_size(size)
        .child(render_spans(theme, spans, index))
}

/// Render a paragraph block: each line as inline markdown spans.
///
/// Assistant prose reads in the UI (sans) font at a comfortable size with
/// generous line height so Markdown replies are effortless to scan.
pub(crate) fn render_paragraph(theme: &Theme, spans: &[MarkdownSpan], index: usize) -> Div {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .mb(px(SPACE_MD))
        .text_size(px(13.5))
        .line_height(px(21.0))
        .font_family(theme.ui_font.clone())
        .text_color(gpui::rgb(theme.fg_primary))
        .child(render_spans(theme, spans, index))
}

/// Render a blockquote block: accent left border, muted text, recursive blocks.
fn render_blockquote(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    blocks: &[ChatBlock],
    msg_idx: usize,
    index: usize,
) -> Div {
    let inner: Vec<Div> = blocks
        .iter()
        .enumerate()
        .map(|(i, b)| render_block(cx, theme, b, msg_idx, index.wrapping_add(i)))
        .collect();
    if inner.is_empty() {
        return div();
    }
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .border_l_2()
        .border_color(gpui::rgb(theme.accent))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .pl(px(SPACE_SM))
        .py(px(SPACE_XS))
        .mb(px(10.0))
        .text_color(gpui::rgb(theme.fg_secondary))
        .children(inner)
}

/// Render an image block: muted pill, never crashes on relative/remote URLs.
fn render_image(theme: &Theme, alt: &str, _src: &str, _index: usize) -> Div {
    let _ = _index;
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(format!("[image: {alt}]"))
}

/// Render a thematic break: 1px hairline.
fn render_thematic_break(theme: &Theme, _index: usize) -> Div {
    let _ = _index;
    div()
        .w_full()
        .min_w_0()
        .h(px(1.0))
        .my(px(SPACE_MD))
        .bg(Background::from(gpui::rgb(theme.border_subtle)))
}
