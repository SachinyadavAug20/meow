/// Native, offline Mermaid diagram renderer.
///
/// Renders a parsed Mermaid diagram into native GPUI elements — no Chromium,
/// no Node, no `mmdc` required.
use gpui::{Background, Context, Div, FontWeight, ParentElement, Styled, Window, div, px};

use crate::{
    preview::mermaid_parse::{Diagram, Edge, Node, NodeShape, parse_mermaid},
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
        Diagram::Flowchart(nodes, edges) => render_flowchart(cx, theme, &nodes, &edges),
        Diagram::Sequence(participants, messages) => {
            render_sequence(cx, theme, &participants, &messages)
        }
        Diagram::Unsupported => unsupported_diagram(theme),
    }
}

/// Render a flowchart: nodes as cards, edges as arrows with labels.
fn render_flowchart(
    _cx: &mut Context<EditorView>,
    theme: &Theme,
    nodes: &[Node],
    edges: &[Edge],
) -> Div {
    let mut el = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .px(px(12.0))
        .py(px(10.0))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .overflow_hidden();
    for node in nodes {
        el = el.child(render_flowchart_node(theme, node));
    }
    for edge in edges {
        el = el.child(render_flowchart_edge(theme, edge));
    }
    el
}

fn render_flowchart_node(theme: &Theme, node: &Node) -> Div {
    let (bg, border) = match node.shape {
        NodeShape::Decision => (gpui::rgb(theme.bg_panel), gpui::rgb(theme.warning)),
        _ => (gpui::rgb(theme.bg_elevated), gpui::rgb(theme.border_subtle)),
    };
    let mut el = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .px(px(10.0))
        .py(px(7.0))
        .bg(Background::from(bg))
        .border_1()
        .border_color(border)
        .rounded(match node.shape {
            NodeShape::Decision => gpui::px(8.0),
            NodeShape::Rounded | NodeShape::Stadium => gpui::px(20.0),
            _ => gpui::px(6.0),
        })
        .text_size(px(13.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .child(node.label.clone());
    if matches!(node.shape, NodeShape::Decision) {
        el = el.child(div().text_color(gpui::rgb(theme.warning)).child("?"));
    }
    el
}

fn render_flowchart_edge(theme: &Theme, edge: &Edge) -> Div {
    let mut el = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .pl(px(24.0))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted));
    el = el.child("→");
    if let Some(label) = &edge.label {
        el = el.child(format!(" {label} ")).child("→");
    }
    el.child(edge.to.clone())
}

/// Render a sequence diagram: participant columns + message arrows.
fn render_sequence(
    _cx: &mut Context<EditorView>,
    theme: &Theme,
    participants: &[String],
    messages: &[(String, String, String)],
) -> Div {
    let col_w = 140.0;
    let mut el = div()
        .flex()
        .flex_row()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(10.0))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .overflow_hidden();
    for p in participants {
        el = el.child(
            div()
                .w(px(col_w))
                .text_center()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::rgb(theme.accent))
                .child(p.clone()),
        );
    }
    el = el.child(div().flex_1());
    for _ in participants {
        el = el.child(
            div()
                .w(px(col_w))
                .h(px(140.0))
                .border_l_1()
                .border_color(gpui::rgb(theme.border_subtle)),
        );
    }
    el = el.child(div().flex_1());
    for (from, to, msg) in messages {
        el = el.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .px(px(24.0))
                .py(px(4.0))
                .text_xs()
                .text_color(gpui::rgb(theme.fg_primary))
                .child(format!("{from} ──▶ {to}"))
                .child(msg.clone()),
        );
    }
    el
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
