/// Flowchart rendering (divs).
use gpui::{Background, Context, Div, FontWeight, ParentElement, Styled, div, px};

use crate::{
    preview::mermaid_parse::{Edge, FlowDirection, Node, NodeShape, Subgraph},
    theme::Theme,
    view::EditorView,
};

#[derive(Clone)]
struct FlowNode {
    id: String,
    label: String,
    shape: NodeShape,
    _cx: f32,
    _cy: f32,
    _w: f32,
    _h: f32,
}
#[derive(Clone)]
struct LayoutState {
    _direction: FlowDirection,
    cols: usize,
    row_h: f32,
    col_w: f32,
    pad: f32,
}
#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
#[derive(Clone)]
struct SubgraphRect {
    _id: String,
    label: String,
    rect: Rect,
}

pub(crate) fn render_flowchart(
    _cx: &mut Context<EditorView>,
    theme: &Theme,
    nodes: &[Node],
    edges: &[Edge],
    subgraphs: &[Subgraph],
    direction: FlowDirection,
) -> Div {
    let stroke = {
        let c = theme.border_active;
        gpui::Rgba {
            r: ((c >> 16) & 0xff) as f32 / 255.0,
            g: ((c >> 8) & 0xff) as f32 / 255.0,
            b: (c & 0xff) as f32 / 255.0,
            a: 0.85,
        }
    };

    let nodes_owned: Vec<FlowNode> = nodes
        .iter()
        .map(|n| FlowNode {
            id: n.id.clone(),
            label: n.label.clone(),
            shape: n.shape,
            _cx: 0.0,
            _cy: 0.0,
            _w: 120.0,
            _h: 40.0,
        })
        .collect();

    let layout = LayoutState {
        _direction: direction,
        cols: 3,
        row_h: 70.0,
        col_w: 150.0,
        pad: 24.0,
    };

    let mut positions: Vec<(f32, f32)> = Vec::with_capacity(nodes_owned.len());
    let pad = layout.pad;
    let col_w = layout.col_w;
    let row_h = layout.row_h;
    for (i, _node) in nodes_owned.iter().enumerate() {
        let col = i % layout.cols;
        let row = i / layout.cols;
        positions.push((pad + col as f32 * col_w, pad + row as f32 * row_h));
    }

    let mut subgraph_rects: Vec<SubgraphRect> = Vec::new();
    for sg in subgraphs {
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for (node, pos) in nodes_owned.iter().zip(&positions) {
            if sg.node_ids.iter().any(|id| id == &node.id) {
                min_x = min_x.min(pos.0 - node._w / 2.0);
                min_y = min_y.min(pos.1 - node._h / 2.0);
                max_x = max_x.max(pos.0 + node._w / 2.0);
                max_y = max_y.max(pos.1 + node._h / 2.0);
            }
        }
        if min_x.is_finite() {
            subgraph_rects.push(SubgraphRect {
                _id: sg.id.clone(),
                label: sg.label.clone(),
                rect: Rect {
                    x: min_x - 14.0,
                    y: min_y - 14.0,
                    w: (max_x - min_x) + 28.0,
                    h: (max_y - min_y) + 40.0,
                },
            });
        }
    }

    let mut container = div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .px(px(12.0))
        .py(px(10.0))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .overflow_hidden();

    for sg in &subgraph_rects {
        container = container.child(
            div()
                .absolute()
                .left(px(sg.rect.x))
                .top(px(sg.rect.y))
                .w(px(sg.rect.w))
                .h(px(sg.rect.h))
                .bg(Background::from(gpui::Rgba {
                    r: 0.12,
                    g: 0.12,
                    b: 0.14,
                    a: 0.35,
                }))
                .border_1()
                .border_color(gpui::Rgba {
                    r: 0.35,
                    g: 0.35,
                    b: 0.40,
                    a: 0.5,
                })
                .rounded(gpui::px(8.0))
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(2.0))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(sg.label.clone()),
                ),
        );
    }

    for edge in edges {
        let from_idx = nodes_owned.iter().position(|n| n.id == edge.from);
        let to_idx = nodes_owned.iter().position(|n| n.id == edge.to);
        if let (Some(fi), Some(ti)) = (from_idx, to_idx) {
            let f = positions[fi];
            let t = positions[ti];
            let dx = t.0 - f.0;
            let dy = t.1 - f.1;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let ux = dx / len;
            let uy = dy / len;
            let pad = 22.0;
            let x0 = f.0 + ux * pad;
            let y0 = f.1 + uy * pad;
            let x1 = t.0 - ux * pad;
            let y1 = t.1 - uy * pad;
            let is_horizontal = dx.abs() >= dy.abs();
            container = container.child(
                div()
                    .absolute()
                    .left(px(if is_horizontal { x0.min(x1) } else { x0 - 1.0 }))
                    .top(px(if is_horizontal { y0 - 1.0 } else { y0.min(y1) }))
                    .w(px(if is_horizontal {
                        (x1 - x0).abs().max(2.0)
                    } else {
                        2.0
                    }))
                    .h(px(if is_horizontal {
                        2.0
                    } else {
                        (y1 - y0).abs().max(2.0)
                    }))
                    .bg(Background::from(stroke)),
            );
        }
    }

    for (node, pos) in nodes_owned.iter().zip(&positions) {
        container = container.child(draw_node_div(theme, stroke, node, pos));
    }

    container
}

fn draw_node_div(theme: &Theme, stroke: gpui::Rgba, node: &FlowNode, pos: &(f32, f32)) -> Div {
    let x = pos.0 - node._w / 2.0;
    let y = pos.1 - node._h / 2.0;
    let fill = match node.shape {
        NodeShape::Decision => {
            let c = theme.warning;
            gpui::Rgba {
                r: ((c >> 16) & 0xff) as f32 / 255.0,
                g: ((c >> 8) & 0xff) as f32 / 255.0,
                b: (c & 0xff) as f32 / 255.0,
                a: 0.12,
            }
        }
        _ => gpui::rgb(theme.bg_elevated),
    };

    let corner_radii = match node.shape {
        NodeShape::Rounded | NodeShape::Stadium => gpui::px(node._h / 2.0),
        _ => gpui::px(6.0),
    };

    let mut el = div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(node._w))
        .h(px(node._h))
        .flex()
        .items_center()
        .justify_center()
        .bg(Background::from(fill))
        .border_1()
        .border_color(stroke)
        .rounded(corner_radii)
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(gpui::rgb(theme.fg_primary))
        .child(node.label.clone());

    if node.shape == NodeShape::Decision {
        let c = theme.warning;
        el = el.child(
            div()
                .absolute()
                .right(px(8.0))
                .top(px(6.0))
                .text_color(gpui::Rgba {
                    r: ((c >> 16) & 0xff) as f32 / 255.0,
                    g: ((c >> 8) & 0xff) as f32 / 255.0,
                    b: (c & 0xff) as f32 / 255.0,
                    a: 1.0,
                })
                .font_weight(FontWeight::BOLD)
                .child("?"),
        );
    }

    el
}
