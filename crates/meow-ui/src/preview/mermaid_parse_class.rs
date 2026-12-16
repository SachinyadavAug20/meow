/// classDiagram parsing.
use crate::preview::mermaid_parse::{ClassDef, ClassRel, Diagram};

/// classDiagram subset: `class Name { ... }` and `Name "1" --> "2" Other`.
pub(crate) fn parse_class_diagram(code: &str) -> Diagram {
    let mut classes: Vec<ClassDef> = Vec::new();
    let mut relationships: Vec<ClassRel> = Vec::new();

    for line in code.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with("classDiagram") || l.starts_with("%%") {
            continue;
        }

        // Class definition: `class Name { ... }`
        if l.starts_with("class ") {
            if let Some(class_def) = parse_class_def(l) {
                classes.push(class_def);
            }
            continue;
        }

        // Relationship: `A "1" --> "1" B` or `A --> B`
        if let Some(rel) = parse_class_rel(l) {
            relationships.push(rel);
        }
    }

    Diagram::Classes {
        classes,
        relationships,
    }
}

/// Parse `class Name { members... }`.
fn parse_class_def(line: &str) -> Option<ClassDef> {
    let rest = line["class ".len()..].trim();
    let brace = rest.find('{')?;
    let id = rest[..brace].trim().to_string();
    let cb = rest[brace..].find('}')? + brace;
    let inner = rest[brace + 1..cb].trim();
    let members: Vec<String> = inner
        .lines()
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty())
        .collect();
    Some(ClassDef { id, members })
}

/// Parse `A "mult" --> "mult" B` or `A --> B`.
fn parse_class_rel(line: &str) -> Option<ClassRel> {
    let arrow_pos = line.find("-->")?;
    let start = &line[..arrow_pos];
    let rest = &line[arrow_pos + 3..];

    // Extract label from `"label"` between `"` quotes.
    let label = if let Some(q1) = rest.find('"') {
        let q2 = rest[q1 + 1..].find('"')? + q1 + 1;
        Some(rest[q1 + 1..q2].to_string())
    } else {
        None
    };

    // Skip past the label and multiplicity to find the `to` node id.
    let to_part = if let Some(q2) = rest.rfind('"') {
        &rest[q2 + 1..]
    } else {
        rest
    };
    let to = to_part.split_whitespace().next()?.to_string();
    let from = start.split_whitespace().last()?.to_string();

    Some(ClassRel {
        from,
        to,
        _label: label,
    })
}
