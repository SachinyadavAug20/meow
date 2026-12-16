use std::path::Path;

use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px,
};
use meow_core::{MarkdownSpan, markdown_inline::parse_inline, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;

use crate::{theme::Theme, view::EditorView};

/// Render inline spans.
pub(crate) fn render_spans(theme: &Theme, spans: &[MarkdownSpan]) -> Div {
    let mut el = div().flex().flex_row().flex_wrap().gap(px(2.0));
    for span in spans {
        match span {
            MarkdownSpan::Text(t) => {
                el = el.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(t.clone()),
                );
            }
            MarkdownSpan::Bold { spans } => {
                el = el.child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(render_spans(theme, spans)),
                );
            }
            MarkdownSpan::Italic { spans } => {
                el = el.child(
                    div()
                        .text_size(px(14.0))
                        .italic()
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(render_spans(theme, spans)),
                );
            }
            MarkdownSpan::Code(s) => {
                el = el.child(
                    div()
                        .text_size(px(12.0))
                        .font_family(theme.code_font.clone())
                        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded(gpui::px(3.0))
                        .px(px(4.0))
                        .py(px(1.0))
                        .text_color(gpui::rgb(theme.accent))
                        .child(s.clone()),
                );
            }
            MarkdownSpan::Strikethrough { spans } => {
                el = el.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .line_through()
                        .child(render_spans(theme, spans)),
                );
            }
            MarkdownSpan::Link { label, url: _ } => {
                el = el.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui::rgb(theme.accent))
                        .cursor_pointer()
                        .underline()
                        .hover(|s| s.text_color(gpui::rgb(theme.fg_primary)))
                        .child(label.clone()),
                );
            }
        }
    }
    el
}

/// Syntax-highlight a code block line-by-line using the engine highlighter.
pub(crate) fn highlight_code(
    highlighter: &Highlighter,
    lang: &str,
    code: &str,
    theme: &Theme,
) -> Div {
    let language = meow_core::Language::from_path(std::path::Path::new(&format!("x.{lang}")));
    let mut el = div().flex().flex_col().gap(px(2.0));
    for line in code.split('\n') {
        let spans = highlighter.highlight_line(language, line);
        let mut row = div().flex().flex_row().gap(px(2.0));
        let mut last_byte = 0;
        for span in &spans {
            let start = clamp_char_boundary(line, span.start_byte);
            let end = clamp_char_boundary(line, span.end_byte);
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
                        .when(span.kind == meow_core::TokenKind::Comment, |this| {
                            this.italic()
                        })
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
                .px(px(10.0))
                .py(px(6.0))
                .border_r_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(h.clone()),
        );
    }
    el
}

pub(crate) fn render_table_row(theme: &Theme, row: &[String], index: usize) -> Div {
    let zebra = index % 2 == 1;
    let mut el = div()
        .flex()
        .flex_row()
        .when(zebra, |this| {
            this.bg(Background::from(gpui::rgb(theme.bg_hover)))
        })
        .text_size(px(13.0))
        .text_color(gpui::rgb(theme.fg_primary));
    for cell in row {
        el = el.child(
            div()
                .flex_1()
                .min_w_0()
                .px(px(10.0))
                .py(px(6.0))
                .border_r_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(render_spans(theme, &parse_inline(cell))),
        );
    }
    el
}

/// Render an image block. Remote (`http://`/`https://`) sources and missing or
/// unreadable local files are never handed to `gpui::img()` (which would hang
/// or OOM on a remote URL); instead a clean inline `[Image: alt]` chip is
/// shown. Local files that exist are rendered natively.
pub(crate) fn render_image_block(
    _view: &mut EditorView,
    _cx: &mut Context<EditorView>,
    theme: &Theme,
    alt: &str,
    src: &str,
    base_dir: Option<&Path>,
) -> Div {
    let resolved = resolve_image_path(src, base_dir);
    let is_remote = src.starts_with("http://") || src.starts_with("https://");
    let usable = !is_remote && resolved.exists();

    let image_content: Div = if usable {
        div().child(gpui::img(resolved).w(px(320.0)).h(px(240.0)))
    } else {
        image_fallback_chip(theme, alt, src)
    };

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .my(px(10.0))
        .child(
            div()
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded(gpui::px(6.0))
                .overflow_hidden()
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .child(image_content),
        )
        .when(!alt.is_empty() && usable, |this| {
            this.child(
                div()
                    .text_xs()
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child(alt.to_string()),
            )
        })
}

/// Fallback chip rendered in place of a remote or missing image.
fn image_fallback_chip(theme: &Theme, alt: &str, src: &str) -> Div {
    let label = if !alt.is_empty() {
        alt.to_string()
    } else {
        format!("[Image: {src}]")
    };
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(320.0))
        .h(px(240.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(6.0))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted))
        .child(label)
}

/// Resolve a (possibly relative) image `src` against `base_dir`.
///
/// Returns the joined path when it exists on disk, otherwise the `src`
/// unchanged (callers treat a non-existent `resolved` as "not usable").
pub(crate) fn resolve_image_path(src: &str, base_dir: Option<&Path>) -> std::path::PathBuf {
    if std::path::Path::new(src).is_absolute() {
        return std::path::PathBuf::from(src);
    }
    if let Some(base) = base_dir {
        let joined = base.join(src);
        if joined.exists() {
            return joined;
        }
    }
    std::path::PathBuf::from(src)
}

/// One-click "Copy" button for a code block.
pub(crate) fn copy_button(cx: &mut Context<EditorView>, theme: &Theme, code: &str) -> Div {
    let code = code.to_string();
    let mut btn = div()
        .w(px(22.0))
        .h(px(18.0))
        .rounded(gpui::px(4.0))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .child("Copy")
        .hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                .text_color(gpui::rgb(theme.fg_primary))
        });
    btn.interactivity()
        .on_click(cx.listener(move |_, _, _, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(code.clone()));
        }));
    btn
}
