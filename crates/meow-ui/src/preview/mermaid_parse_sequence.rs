/// SequenceDiagram parsing.
use crate::preview::mermaid_parse::Diagram;

/// sequenceDiagram subset: `A->>B: message`.
pub(crate) fn parse_sequence(code: &str) -> Diagram {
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
