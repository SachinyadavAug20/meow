//! Code block Markdown rendering for Luna chat bubbles.
//!
//! Syntax-highlighted code cards with language header, Copy button, and
//! horizontal scrolling for wide lines.

use crate::{theme::Theme, tokens::*, view::EditorView};
use gpui::{
    ClipboardItem, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_core::{
    Language, NativeHighlighter, SyntaxHighlighter, TokenKind, utf8::clamp_char_boundary,
};

/// Render a fenced code block as a crisp `0px` card: language header + Copy
/// button + `.overflow_x_scroll()` so wide code lines never break bubble width.
pub(crate) fn render_code_block(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    lang: &str,
    code: &str,
    index: usize,
) -> Div {
    let _ = index;
    let code = code.to_string();
    let code_clip = code.clone();
    let highlighter = NativeHighlighter::new();
    let language = Language::from_fence_tag(lang).unwrap_or(Language::PlainText);

    div()
        .flex()
        .flex_col()
        .gap(px(0.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .overflow_hidden()
        .w_full()
        .min_w_0()
        // Top bar: language label + Copy button.
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(8.0))
                .py(px(3.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(
                    div()
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(SharedString::from(if lang.is_empty() {
                            "text".to_string()
                        } else {
                            lang.to_string()
                        })),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .text_size(px(TEXT_MICRO))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(theme.fg_primary))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded_none()
                        .cursor_pointer()
                        .child("Copy")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                this.session.workspace.set_status("Copied code block");
                                mut_cx.write_to_clipboard(ClipboardItem::new_string(
                                    code_clip.clone(),
                                ));
                                this.push_toast(
                                    crate::toast::ToastKind::Info,
                                    "Copied code block",
                                    mut_cx,
                                );
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
        // Body: syntax highlighted line-by-line with horizontal scroll.
        .child(
            div()
                .id(("luna-code", index))
                .overflow_x_scroll()
                .flex()
                .flex_col()
                .gap(px(0.0))
                .px(px(8.0))
                .py(px(6.0))
                .bg(gpui::Background::from(gpui::rgb(theme.background)))
                .font_family(theme.code_font.clone())
                .text_size(px(11.0))
                .w_full()
                .min_w_0()
                .children(render_code_lines(&code, language, &highlighter, theme)),
        )
}

/// Render each line of `code` with syntax highlighting.
fn render_code_lines(
    code: &str,
    language: Language,
    highlighter: &NativeHighlighter,
    theme: &Theme,
) -> Vec<Div> {
    let mut rows: Vec<Div> = Vec::new();
    for line in code.split('\n') {
        let spans = highlighter.highlight_line(language, line);
        let mut row = div().flex().flex_row().gap(px(0.0));
        let mut last_byte = 0usize;
        for span in &spans {
            let start = clamp_char_boundary(line, span.start_byte);
            let end = clamp_char_boundary(line, span.end_byte);
            if start > last_byte {
                row = row.child(plain_text(&line[last_byte..start], theme));
            }
            if end > start {
                let color = theme.syntax_color(span.kind);
                let mut span_el = div()
                    .text_size(px(11.0))
                    .text_color(gpui::rgb(color))
                    .child(line[start..end].to_string());
                if span.kind == TokenKind::Comment {
                    span_el = span_el.italic();
                }
                row = row.child(span_el);
            }
            last_byte = end;
        }
        if last_byte < line.len() {
            row = row.child(plain_text(&line[last_byte..], theme));
        }
        rows.push(row);
    }
    rows
}

/// Plain (un-highlighted) monospace text run.
fn plain_text(text: &str, theme: &Theme) -> Div {
    div()
        .text_size(px(11.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .child(text.to_string())
}
