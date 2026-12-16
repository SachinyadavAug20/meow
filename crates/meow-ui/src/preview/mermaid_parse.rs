/// Parsers for a small, useful subset of Mermaid (`flowchart`/`graph` and
/// `sequenceDiagram`).
/// A parsed node in the diagram.
#[derive(Debug, Clone)]
pub(crate) struct Node {
    pub _id: String,
    pub label: String,
    pub shape: NodeShape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeShape {
    Rect,
    Decision,
    Rounded,
    Stadium,
}

/// A parsed edge.
#[derive(Debug, Clone)]
pub(crate) struct Edge {
    pub _from: String,
    pub to: String,
    pub label: Option<String>,
}

/// A parsed diagram.
pub(crate) enum Diagram {
    Flowchart(Vec<Node>, Vec<Edge>),
    Sequence(Vec<String>, Vec<(String, String, String)>),
    Unsupported,
}

/// Parse Mermaid source into a `Diagram`.
pub(crate) fn parse_mermaid(code: &str) -> Diagram {
    let first_line = code.lines().next().unwrap_or("").trim();
    if first_line.starts_with("sequenceDiagram") {
        return parse_sequence(code);
    }
    if first_line.starts_with("flowchart") || first_line.starts_with("graph") {
        return parse_flowchart(code);
    }
    Diagram::Unsupported
}

/// flowchart / graph subset.
fn parse_flowchart(code: &str) -> Diagram {
    let mut nodes: Vec<Node> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    for line in code.lines() {
        let l = line.trim();
        if l.is_empty()
            || l.starts_with("flowchart")
            || l.starts_with("graph")
            || l.starts_with("%%")
            || l.starts_with("---")
        {
            continue;
        }
        if let Some(node) = parse_node_def(l) {
            nodes.push(node);
            continue;
        }
        if let Some(edge) = parse_edge(l) {
            edges.push(edge);
        }
    }
    Diagram::Flowchart(nodes, edges)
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
                // Distinguish [Label] (Rect) from ([Label]) (Stadium).
                if line.trim_start().starts_with("([") {
                    NodeShape::Stadium
                } else {
                    NodeShape::Rect
                }
            } else {
                shape
            };
            return Some(Node {
                _id: id,
                label,
                shape,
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
    let arrow = line.find("-->")?;
    let start = &line[..arrow];
    let rest = &line[arrow + 3..];
    let (label, to_part) = if let Some(lb) = rest.find('|') {
        let rb = rest.find('}')?;
        (Some(rest[lb + 1..rb].trim().to_string()), &rest[rb + 1..])
    } else {
        (None, rest)
    };
    let from = start.split_whitespace().next()?.to_string();
    let to = to_part.split_whitespace().next()?.to_string();
    Some(Edge {
        _from: from,
        to,
        label,
    })
}

/// sequenceDiagram subset: `A->>B: message`.
fn parse_sequence(code: &str) -> Diagram {
    let mut participants: Vec<String> = Vec::new();
    let mut messages: Vec<(String, String, String)> = Vec::new();
    for line in code.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with("sequenceDiagram") || l.starts_with("%%") {
            continue;
        }
        if let Some((a, b, msg)) = parse_seq_msg(l) {
            if !participants.iter().any(|p| p == &a) {
                participants.push(a.clone());
            }
            if !participants.iter().any(|p| p == &b) {
                participants.push(b.clone());
            }
            messages.push((a, b, msg));
        }
    }
    Diagram::Sequence(participants, messages)
}

fn parse_seq_msg(line: &str) -> Option<(String, String, String)> {
    let arrow = line.find("->>")?;
    let from = line[..arrow].trim().to_string();
    let rest = &line[arrow + 3..];
    let colon = rest.find(':')?;
    let to = rest[..colon].trim().to_string();
    let msg = rest[colon + 1..].trim().to_string();
    Some((from, to, msg))
}
