/// Native, offline Mermaid diagram renderer.
///
/// Dispatches to flowchart, sequence, or class-diagram rendering based on the
/// parsed diagram type. Renders into positioned GPUI divs — no Chromium, no
/// Node, no `mmdc` required.
///
/// On parse failure, renders an error card followed by the raw source block
/// so the user can see what went wrong.
use gpui::{Background, Context, Div, ParentElement, Styled, Window, div, px, relative};

use crate::{
    preview::mermaid_class::render_class_diagram,
    preview::mermaid_flowchart::render_flowchart,
    preview::mermaid_parse::{Diagram, parse_mermaid},
    preview::mermaid_sequence::render_sequence,
    preview::render_preview_error,
    theme::Theme,
    view::EditorView,
};

/// Render a Mermaid block (fenced ```mermaid or a standalone .mmd file).
pub fn render_mermaid(
    _view: &mut EditorView,
    _window: &mut Window,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    code: &str,
    _base_name: &str,
) -> Div {
    match parse_mermaid(code) {
        Ok(Diagram::Flowchart {
            nodes,
            edges,
            subgraphs,
            direction,
        }) => render_flowchart(cx, theme, &nodes, &edges, &subgraphs, direction),
        Ok(Diagram::Sequence(participants, messages)) => {
            render_sequence(cx, theme, &participants, &messages)
        }
        Ok(Diagram::Classes {
            classes,
            relationships,
        }) => render_class_diagram(cx, theme, &classes, &relationships),
        Err(msg) => mermaid_error_card(theme, &msg, code),
    }
}

/// Render an error card for a failed Mermaid diagram, followed by the raw
/// source block so the user can see what didn't parse.
fn mermaid_error_card(theme: &Theme, msg: &str, code: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(
            div()
                .px(px(14.0))
                .py(px(10.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .min_w(px(0.0))
                .max_w(px(860.0))
                .child(render_preview_error(theme, "Invalid Mermaid diagram", msg))
                .child(
                    div()
                        .bg(Background::from(gpui::rgb(theme.bg_panel)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded(gpui::px(6.0))
                        .overflow_hidden()
                        .child(
                            div().px(px(10.0)).py(px(8.0)).overflow_hidden().child(
                                div()
                                    .font_family(theme.code_font.clone())
                                    .text_size(px(12.0))
                                    .line_height(relative(1.45))
                                    .text_color(gpui::rgb(theme.fg_primary))
                                    .child(render_code_spans(theme, code)),
                            ),
                        ),
                ),
        )
}

/// Render raw source code as plain text spans (no syntax highlighting).
fn render_code_spans(theme: &Theme, code: &str) -> Div {
    let mut el = div().flex().flex_col().gap(px(2.0));
    for line in code.split('\n') {
        el = el.child(
            div()
                .text_size(px(12.0))
                .font_family(theme.code_font.clone())
                .text_color(gpui::rgb(theme.fg_primary))
                .child(line.to_string()),
        );
    }
    el
}
