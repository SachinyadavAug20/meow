/// Parsers for a useful subset of Mermaid (`flowchart`/`graph`,
/// `sequenceDiagram`, `classDiagram`).
///
/// A parsed node in the diagram.
#[derive(Debug, Clone)]
pub(crate) struct Node {
    pub id: String,
    pub label: String,
    pub shape: NodeShape,
    /// Optional subgraph this node belongs to.
    pub subgraph: Option<String>,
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
    pub from: String,
    pub to: String,
    pub _label: Option<String>,
    pub _arrow: ArrowKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArrowKind {
    /// ` --> ` solid arrow
    Standard,
    /// ` -.-> ` dotted arrow
    Dotted,
    /// ` ==> ` thick arrow
    Thick,
}

/// A parsed subgraph grouping.
#[derive(Debug, Clone)]
pub(crate) struct Subgraph {
    pub id: String,
    pub label: String,
    pub node_ids: Vec<String>,
}

/// A parsed class (classDiagram).
#[derive(Debug, Clone)]
pub(crate) struct ClassDef {
    pub id: String,
    /// Fields/methods lines (displayed below the name).
    pub members: Vec<String>,
}

/// A parsed class relationship (classDiagram).
#[derive(Debug, Clone)]
pub(crate) struct ClassRel {
    pub from: String,
    pub to: String,
    pub _label: Option<String>,
}

/// A parsed diagram.
pub(crate) enum Diagram {
    Flowchart {
        nodes: Vec<Node>,
        edges: Vec<Edge>,
        subgraphs: Vec<Subgraph>,
        direction: FlowDirection,
    },
    Sequence(Vec<String>, Vec<(String, String, String)>),
    Classes {
        classes: Vec<ClassDef>,
        relationships: Vec<ClassRel>,
    },
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FlowDirection {
    TopBottom,
    BottomTop,
    LeftRight,
    RightLeft,
}

/// Parse Mermaid source into a `Diagram`.
pub(crate) fn parse_mermaid(code: &str) -> Diagram {
    let first_line = code.lines().next().unwrap_or("").trim();
    if first_line.starts_with("sequenceDiagram") {
        return parse_sequence(code);
    }
    if first_line.starts_with("classDiagram") {
        return parse_class_diagram(code);
    }
    if first_line.starts_with("flowchart") || first_line.starts_with("graph") {
        return parse_flowchart(code);
    }
    Diagram::Unsupported
}

use crate::preview::mermaid_parse_class::parse_class_diagram;
use crate::preview::mermaid_parse_flowchart::parse_flowchart;
use crate::preview::mermaid_parse_sequence::parse_sequence;
