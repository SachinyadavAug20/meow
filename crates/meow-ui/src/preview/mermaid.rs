/// Native, offline Mermaid diagram renderer.
///
/// Dispatches to flowchart, sequence, or class-diagram rendering based on the
/// parsed diagram type. Renders into positioned GPUI divs — no Chromium, no
/// Node, no `mmdc` required.
use gpui::{Background, Context, Div, ParentElement, Styled, Window, div, px};

use crate::{
    preview::mermaid_class::render_class_diagram,
    preview::mermaid_flowchart::render_flowchart,
    preview::mermaid_parse::{Diagram, parse_mermaid},
    preview::mermaid_sequence::render_sequence,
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
        Diagram::Flowchart {
            nodes,
            edges,
            subgraphs,
            direction,
        } => render_flowchart(cx, theme, &nodes, &edges, &subgraphs, direction),
        Diagram::Sequence(participants, messages) => {
            render_sequence(cx, theme, &participants, &messages)
        }
        Diagram::Classes {
            classes,
            relationships,
        } => render_class_diagram(cx, theme, &classes, &relationships),
        Diagram::Unsupported => unsupported_diagram(theme),
    }
}

fn unsupported_diagram(theme: &Theme) -> Div {
    div()
        .h(px(120.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(6.0))
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted))
        .child("Mermaid diagram not yet supported — switch to [Source] to view raw text")
}
