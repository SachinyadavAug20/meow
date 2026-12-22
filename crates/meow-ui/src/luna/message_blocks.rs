//! Block-aware rendering for Luna chat messages.
//!
//! Splits an assistant reply into `ChatBlock`s (plain paragraphs and
//! triple-backtick fenced code blocks) so fenced code blocks render as crisp
//! `0px` cards with syntax highlighting and a Copy button instead of being
//! flattened into a single inline blob. Deterministic and zero-dependency.

use crate::{preview::markdown_render::render_spans, theme::Theme, tokens::*, view::EditorView};
use gpui::{
    ClipboardItem, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, SharedString,
    Styled, div, px,
};
use meow_core::{
    Language, NativeHighlighter, SyntaxHighlighter, TokenKind, markdown_inline::parse_inline,
    utf8::clamp_char_boundary,
};

/// One block of an assistant reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatBlock {
    Paragraph(String),
    CodeBlock { lang: String, code: String },
}

/// Parse `text` into blocks, splitting on triple-backtick fences.
///
/// An unclosed fence (e.g. while the stream is still in flight) is treated as
/// an open code block so the UI never swallows trailing text.
pub fn parse_chat_blocks(text: &str) -> Vec<ChatBlock> {
    let mut blocks: Vec<ChatBlock> = Vec::new();
    let mut para: Vec<String> = Vec::new();
    let mut in_code = false;
    let mut lang = String::new();
    let mut code: Vec<String> = Vec::new();

    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("```") {
            if !in_code {
                // Fence opening: flush any pending paragraph first.
                if !para.is_empty() {
                    blocks.push(ChatBlock::Paragraph(para.join("\n")));
                    para.clear();
                }
                in_code = true;
                lang = rest.trim().to_string();
            } else {
                // Fence closing: emit the code block.
                blocks.push(ChatBlock::CodeBlock {
                    lang: lang.clone(),
                    code: code.join("\n"),
                });
                code.clear();
                lang.clear();
                in_code = false;
            }
        } else if in_code {
            code.push(line.to_string());
        } else {
            para.push(line.to_string());
        }
    }

    // Flush any trailing content. An unclosed fence is still emitted as a code
    // block so streaming text isn't lost.
    if in_code {
        blocks.push(ChatBlock::CodeBlock {
            lang,
            code: code.join("\n"),
        });
    } else if !para.is_empty() {
        blocks.push(ChatBlock::Paragraph(para.join("\n")));
    }
    blocks
}

/// Render a paragraph block: each line as inline markdown spans.
pub(crate) fn render_paragraph(text: &str, theme: &Theme) -> Div {
    let mut el = div().flex().flex_col().gap(px(2.0));
    for (i, line) in text.split('\n').enumerate() {
        if line.is_empty() {
            el = el.child(div().min_h(px(4.0)));
        } else {
            el = el.child(render_spans(theme, &parse_inline(line), i));
        }
    }
    el
}

/// Render a fenced code block as a crisp `0px` card: language top bar +
/// syntax-highlighted body + Copy button.
pub(crate) fn render_code_block(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    lang: &str,
    code: &str,
) -> Div {
    // Own `code` so the Copy listener can move it out without borrowing issues.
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
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
        // Body: syntax highlighted line-by-line.
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(0.0))
                .px(px(8.0))
                .py(px(6.0))
                .bg(gpui::Background::from(gpui::rgb(theme.background)))
                .font_family(theme.code_font.clone())
                .text_size(px(11.0))
                .children(render_code_lines(&code, language, &highlighter, theme)),
        )
}

/// Render each line of `code` with syntax highlighting (falling back to
/// `theme.fg_primary` monospace for unknown languages).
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_plain_paragraph() {
        let blocks = parse_chat_blocks("hello world\nsecond line");
        assert_eq!(
            blocks,
            vec![ChatBlock::Paragraph("hello world\nsecond line".to_string())]
        );
    }

    #[test]
    fn parse_fenced_code_block() {
        let blocks = parse_chat_blocks("intro\n```rust\nfn main() {}\n```\noutro");
        assert_eq!(
            blocks,
            vec![
                ChatBlock::Paragraph("intro".to_string()),
                ChatBlock::CodeBlock {
                    lang: "rust".to_string(),
                    code: "fn main() {}".to_string()
                },
                ChatBlock::Paragraph("outro".to_string()),
            ]
        );
    }

    #[test]
    fn parse_unclosed_fence_still_emits_code_block() {
        let blocks = parse_chat_blocks("```rust\nfn main() {}\n");
        assert_eq!(
            blocks,
            vec![ChatBlock::CodeBlock {
                lang: "rust".to_string(),
                code: "fn main() {}".to_string()
            }]
        );
    }

    #[test]
    fn parse_multiple_blocks() {
        let blocks = parse_chat_blocks("a\n```\nb\n```\nc");
        assert_eq!(
            blocks,
            vec![
                ChatBlock::Paragraph("a".to_string()),
                ChatBlock::CodeBlock {
                    lang: "".to_string(),
                    code: "b".to_string()
                },
                ChatBlock::Paragraph("c".to_string()),
            ]
        );
    }
}
