use std::ops::Range;

use gpui::prelude::FluentBuilder;
use gpui::{
    AbsoluteLength, Background, Context, Div, FontStyle, FontWeight, HighlightStyle, Hsla,
    InteractiveElement, InteractiveText, IntoElement, ParentElement, StrikethroughStyle, Styled,
    StyledText, TextStyle, UnderlineStyle, div, px, rgb,
};
use meow_core::{MarkdownSpan, markdown_inline::parse_inline, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;

use crate::{theme::Theme, view::EditorView};

/// Render inline spans into flowing text.
///
/// Uses [`StyledText`] so prose, bold, italic, inline code, and links wrap at
/// word boundaries like a real browser instead of being forced into separate
/// blocks. Links are clickable via [`InteractiveText`].
pub(crate) fn render_spans(theme: &Theme, spans: &[MarkdownSpan]) -> impl IntoElement {
    let base = TextStyle {
        color: Hsla::from(rgb(theme.fg_primary)),
        font_size: AbsoluteLength::Pixels(px(14.0)),
        font_family: theme.ui_font.clone().into(),
        ..TextStyle::default()
    };

    let mut pieces: Vec<(String, HighlightStyle, Option<String>)> = Vec::new();
    collect_spans(spans, theme, &mut pieces);

    let mut text = String::new();
    let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    let mut links: Vec<(Range<usize>, String)> = Vec::new();
    for (txt, style, url) in &pieces {
        let start = text.len();
        text.push_str(txt);
        let end = text.len();
        if start < end {
            highlights.push((start..end, *style));
        }
        if let Some(url) = url {
            links.push((start..end, url.clone()));
        }
    }

    let styled = StyledText::new(text).with_default_highlights(&base, highlights);

    let mut interactive = InteractiveText::new("markdown-inline", styled);
    if !links.is_empty() {
        let ranges: Vec<Range<usize>> = links.iter().map(|(r, _)| r.clone()).collect();
        let urls: Vec<String> = links.iter().map(|(_, u)| u.clone()).collect();
        interactive = interactive.on_click(ranges, move |ix, _window, app| {
            if let Some(url) = urls.get(ix) {
                app.open_url(url);
            }
        });
    }
    interactive
}

/// Recursively flatten [`MarkdownSpan`]s into `(text, style, url)` pieces.
fn collect_spans(
    spans: &[MarkdownSpan],
    theme: &Theme,
    out: &mut Vec<(String, HighlightStyle, Option<String>)>,
) {
    let accent = Hsla::from(rgb(theme.accent));
    let code_bg = Hsla::from(rgb(theme.bg_elevated));
    let link_underline = UnderlineStyle {
        thickness: px(1.0),
        color: None,
        wavy: false,
    };
    for span in spans {
        match span {
            MarkdownSpan::Text(t) => {
                out.push((t.clone(), HighlightStyle::default(), None));
            }
            MarkdownSpan::Bold { spans } => {
                let mut sub = Vec::new();
                collect_spans(spans, theme, &mut sub);
                for (t, s, u) in sub {
                    out.push((
                        t,
                        HighlightStyle {
                            font_weight: Some(FontWeight::BOLD),
                            ..s
                        },
                        u,
                    ));
                }
            }
            MarkdownSpan::Italic { spans } => {
                let mut sub = Vec::new();
                collect_spans(spans, theme, &mut sub);
                for (t, s, u) in sub {
                    out.push((
                        t,
                        HighlightStyle {
                            font_style: Some(FontStyle::Italic),
                            ..s
                        },
                        u,
                    ));
                }
            }
            MarkdownSpan::Code(s) => {
                out.push((
                    s.clone(),
                    HighlightStyle {
                        color: Some(accent),
                        background_color: Some(code_bg),
                        ..HighlightStyle::default()
                    },
                    None,
                ));
            }
            MarkdownSpan::Strikethrough { spans } => {
                let mut sub = Vec::new();
                collect_spans(spans, theme, &mut sub);
                for (t, s, u) in sub {
                    out.push((
                        t,
                        HighlightStyle {
                            strikethrough: Some(StrikethroughStyle::default()),
                            ..s
                        },
                        u,
                    ));
                }
            }
            MarkdownSpan::Link { label, url } => {
                out.push((
                    label.clone(),
                    HighlightStyle {
                        color: Some(accent),
                        underline: Some(link_underline),
                        ..HighlightStyle::default()
                    },
                    Some(url.clone()),
                ));
            }
        }
    }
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
                .overflow_hidden()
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
                .overflow_hidden()
                .px(px(10.0))
                .py(px(6.0))
                .border_r_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(render_spans(theme, &parse_inline(cell))),
        );
    }
    el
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
