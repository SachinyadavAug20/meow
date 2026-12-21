//! Reply drafter for the Human voice engine.
//!
//! Given pasted context (a GitHub PR review comment, issue thread, or
//! message), a short intent, retrieved RAG snippets, and the user's
//! `human-voice.md`, produces a single crisp draft in the user's voice.
//! Strictly draft-only: outputs editable text with `Copy` / `Open in Tab`
//! actions. Never auto-posts to GitHub or any external service.
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::fmt;

/// Input to the reply drafter.
#[derive(Debug, Clone, Default)]
pub struct DraftInput {
    /// The incoming comment/thread/message being replied to.
    pub incoming: String,
    /// Short user intent (e.g. "agree with fix, explain OS threads over tokio").
    pub intent: String,
    /// RAG snippets retrieved from the personal workspace index.
    pub rag_snippets: Vec<String>,
    /// The user's voice skill text.
    pub voice_skill: String,
}

/// A draft reply, ready for the user to edit, copy, or open in a tab.
#[derive(Debug, Clone, Default)]
pub struct DraftReply {
    /// The draft text in the user's voice.
    pub text: String,
    /// Whether any RAG snippets were cited.
    pub cited_rag: bool,
}

impl DraftReply {
    /// Body suitable for an editable buffer / text field.
    pub fn body(&self) -> &str {
        &self.text
    }
}

/// Generate a draft reply in the user's voice.
///
/// Deterministic template: applies voice rules, acknowledges the incoming
/// comment, states the intent, weaves in RAG citations where relevant, and
/// signs off naturally. Never contacts the network.
pub fn draft_reply(input: &DraftInput) -> DraftReply {
    let mut out = String::new();

    // Open naturally, mirroring the user's greeting tendency.
    let greeting = pick_greeting(&input.voice_skill);
    if !greeting.is_empty() {
        out.push_str(&format!("{greeting},\n\n"));
    }

    // Acknowledge what was said (echo back the core point briefly).
    let incoming_summary = summarize(&input.incoming);
    if !incoming_summary.is_empty() {
        out.push_str(&format!("Thanks for the feedback — {incoming_summary}\n\n"));
    }

    // State the intent in the user's voice.
    out.push_str(&format!("{}\n\n", input.intent));

    // Weave in RAG citations where relevant.
    if !input.rag_snippets.is_empty() {
        out.push_str("Related context from my notes:\n");
        for snippet in input.rag_snippets.iter() {
            out.push_str(&format!("- {snippet}\n"));
        }
        out.push('\n');
    }

    // Sign off naturally.
    let signoff = pick_signoff(&input.voice_skill);
    if !signoff.is_empty() {
        out.push_str(&format!("{signoff},\n"));
    }
    out.push_str("— meow\n");

    DraftReply {
        text: out,
        cited_rag: !input.rag_snippets.is_empty(),
    }
}

/// Pick a greeting from the voice skill, if present.
fn pick_greeting(skill: &str) -> String {
    for g in ["hi", "hey", "hello", "greetings"] {
        if skill.to_lowercase().contains(&format!("greetings: {g}")) {
            return g.to_string();
        }
    }
    String::new()
}

/// Pick a sign-off from the voice skill, if present.
fn pick_signoff(skill: &str) -> String {
    for s in ["thanks", "best", "cheers", "regards"] {
        if skill.to_lowercase().contains(&format!("sign-offs: {s}")) {
            return s.to_string();
        }
    }
    String::new()
}

/// Brief summary of incoming text: first non-empty sentence or first line.
fn summarize(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        return String::new();
    }
    // Take up to the first sentence terminator, or first line.
    for (i, c) in text.char_indices() {
        if (c == '.' || c == '!' || c == '?') && i > 5 {
            return text[..=i].trim().to_string();
        }
    }
    text.lines().next().unwrap_or("").trim().to_string()
}

impl fmt::Display for DraftReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_acknowledges_and_states_intent() {
        let input = DraftInput {
            incoming: "The sidebar overflows on narrow viewports. Can you fix it?".to_string(),
            intent: "Agree with the fix and explain we use a fixed 360px dock width.".to_string(),
            rag_snippets: vec![],
            voice_skill: "greetings: hi\\nsign-offs: thanks\\n".to_string(),
        };
        let draft = draft_reply(&input);
        assert!(draft.text.contains("fix"));
        assert!(!draft.cited_rag);
    }

    #[test]
    fn draft_cites_rag_snippets() {
        let input = DraftInput {
            incoming: "hi".to_string(),
            intent: "done".to_string(),
            rag_snippets: vec!["we use OS threads over tokio".into()],
            voice_skill: "".into(),
        };
        let draft = draft_reply(&input);
        assert!(draft.cited_rag);
        assert!(draft.text.contains("Related context from my notes"));
    }
}
