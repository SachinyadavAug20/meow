/// Flowchart / graph parsing.
use crate::preview::mermaid_parse::{ArrowKind, Edge, FlowDirection, Node, NodeShape, Subgraph};

/// flowchart / graph subset with subgraph support.
pub(crate) fn parse_flowchart(code: &str) -> crate::preview::mermaid_parse::Diagram {
    let mut nodes: Vec<Node> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut subgraphs: Vec<Subgraph> = Vec::new();
    let mut direction = FlowDirection::TopBottom;

    // Detect direction from first line: `flowchart TB`, `flowchart LR`, etc.
    if let Some(first) = code.lines().next() {
        let trimmed = first.trim();
        for tok in trimmed.split_whitespace().skip(1) {
            match tok {
                "TB" => direction = FlowDirection::TopBottom,
                "BT" => direction = FlowDirection::BottomTop,
                "LR" => direction = FlowDirection::LeftRight,
                "RL" => direction = FlowDirection::RightLeft,
                _ => {}
            }
        }
    }

    let mut current_subgraph: Option<String> = None;
    let mut subgraph_nodes: Vec<String> = Vec::new();
    let mut subgraph_label = String::new();

    for line in code.lines() {
        let l = line.trim();
        if l.is_empty()
            || l.starts_with("flowchart")
            || l.starts_with("graph")
            || l.starts_with("%%")
        {
            continue;
        }

        // Subgraph start: `subgraph id["label"]`
        if let Some((sid, slabel)) = parse_subgraph_start(l) {
            if let Some(psid) = current_subgraph.take() {
                subgraphs.push(Subgraph {
                    id: psid,
                    label: subgraph_label.clone(),
                    node_ids: subgraph_nodes,
                });
                subgraph_nodes = Vec::new();
            }
            current_subgraph = Some(sid.clone());
            subgraph_label = slabel;
            continue;
        }

        // Subgraph end: `end`
        if l == "end" {
            if let Some(psid) = current_subgraph.take() {
                subgraphs.push(Subgraph {
                    id: psid,
                    label: subgraph_label.clone(),
                    node_ids: std::mem::take(&mut subgraph_nodes),
                });
            }
            continue;
        }

        // Inside a subgraph, collect node ids.
        if current_subgraph.is_some() {
            if let Some(node) = parse_node_def(l) {
                let mut node = node;
                node.subgraph = current_subgraph.clone();
                subgraph_nodes.push(node.id.clone());
                nodes.push(node);
                continue;
            }
            // Edge inside subgraph.
            if let Some(edge) = parse_edge(l) {
                edges.push(edge);
                continue;
            }
            continue;
        }

        // Top-level node definition.
        if let Some(node) = parse_node_def(l) {
            nodes.push(node);
            continue;
        }

        // Top-level edge definition.
        if let Some(edge) = parse_edge(l) {
            edges.push(edge);
        }
    }

    // Flush last subgraph.
    if let Some(psid) = current_subgraph.take() {
        subgraphs.push(Subgraph {
            id: psid,
            label: subgraph_label,
            node_ids: subgraph_nodes,
        });
    }

    crate::preview::mermaid_parse::Diagram::Flowchart {
        nodes,
        edges,
        subgraphs,
        direction,
    }
}

/// Parse `subgraph id["label"]` or `subgraph id`.
fn parse_subgraph_start(line: &str) -> Option<(String, String)> {
    if !line.starts_with("subgraph ") {
        return None;
    }
    let rest = line["subgraph ".len()..].trim();
    let id_end = rest.find(['[', ' ']).unwrap_or(rest.len());
    let id = rest[..id_end].trim().to_string();
    let label = if let Some(ob) = rest.find('[') {
        let cb = rest[ob..].find(']')? + ob;
        rest[ob + 1..cb].to_string()
    } else {
        id.clone()
    };
    Some((id, label))
}

fn parse_node_def(line: &str) -> Option<Node> {
    for (open, close, shape) in [
        ('[', ']', NodeShape::Rect),
        ('{', '}', NodeShape::Decision),
        (')', '(', NodeShape::Rounded),
        ('[', ']', NodeShape::Stadium),
    ] {
        if let Some((id, label)) = extract_bracketed(line, open, close) {
            let shape = if open == '[' && close == ']' {
                if line.trim_start().starts_with("([") {
                    NodeShape::Stadium
                } else {
                    NodeShape::Rect
                }
            } else {
                shape
            };
            return Some(Node {
                id,
                label,
                shape,
                subgraph: None,
            });
        }
    }
    None
}

/// Extract `id<open>...label...<close>` where id precedes the opening bracket.
fn extract_bracketed(line: &str, open: char, close: char) -> Option<(String, String)> {
    let oi = line.find(open)?;
    let ci = line[oi..].find(close)? + oi;
    let id = line[..oi].split_whitespace().next()?.to_string();
    let label = line[oi + 1..ci].trim().to_string();
    if id.is_empty() {
        return None;
    }
    Some((id, label))
}

fn parse_edge(line: &str) -> Option<Edge> {
    // Try arrow types in order of length (longest first).
    let (arrow_str, arrow_kind) = if line.contains("==>") {
        ("==>", ArrowKind::Thick)
    } else if line.contains("-.->") {
        ("-.->", ArrowKind::Dotted)
    } else if line.contains("-->") {
        ("-->", ArrowKind::Standard)
    } else {
        return None;
    };

    let arrow_pos = line.find(arrow_str)?;
    let start = &line[..arrow_pos];
    let rest = &line[arrow_pos + arrow_str.len()..];

    // Edge label: `|label|`
    let (label, to_part) = if let Some(lb) = rest.find('|') {
        let rb = rest[lb..].find('}')? + lb;
        (Some(rest[lb + 1..rb].trim().to_string()), &rest[rb + 1..])
    } else {
        (None, rest)
    };

    let from = start.split_whitespace().next()?.to_string();
    let to = to_part
        .split_whitespace()
        .next()?
        .trim_end_matches([';', ','])
        .to_string();

    Some(Edge {
        from,
        to,
        _label: label,
        _arrow: arrow_kind,
    })
}
