//! Question Gate: deterministic extraction of structured clarifying questions
//! from the LLM's clarifying pass.
//!
//! Rejects freeform prose that tries to skip straight to code edits. Questions
//! are parsed from a strict JSON schema emitted by the LLM; any question not
//! matching the schema is dropped so the agent can never silently guess.

use serde::{Deserialize, Serialize};

/// A single clarifying question the LLM may ask before execution begins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClarifyingQuestion {
    /// Stable machine id used to match answers back to questions.
    pub id: String,
    /// Human-readable prompt shown to the user.
    pub prompt: String,
    /// Suggested multiple-choice answers.
    pub options: Vec<String>,
    /// Whether the user may supply a freeform custom answer.
    pub allow_custom: bool,
    /// The user's answer, once provided.
    pub answer: Option<String>,
    /// Whether this question must be answered before execution may begin.
    pub required: bool,
}

impl ClarifyingQuestion {
    /// Construct a required question.
    pub fn required(id: impl Into<String>, prompt: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            prompt: prompt.into(),
            options: Vec::new(),
            allow_custom: true,
            answer: None,
            required: true,
        }
    }

    /// Return `true` if this question has been answered.
    pub fn is_answered(&self) -> bool {
        self.answer.is_some() && !self.answer.as_deref().unwrap_or("").is_empty()
    }

    /// Select an option by index, rejecting out-of-range indices.
    pub fn select_option(&mut self, index: usize) -> bool {
        if self.options.is_empty() || index >= self.options.len() {
            return false;
        }
        self.answer = Some(self.options[index].clone());
        true
    }

    /// Record a custom freeform answer when allowed.
    pub fn set_custom(&mut self, answer: impl Into<String>) -> bool {
        if !self.allow_custom {
            return false;
        }
        let answer = answer.into();
        if answer.is_empty() {
            return false;
        }
        self.answer = Some(answer);
        true
    }
}

/// JSON envelope produced by the LLM's clarifying pass.
#[derive(Debug, Clone, Deserialize)]
struct QuestionEnvelope {
    questions: Vec<ClarifyingQuestion>,
}

/// Parse an LLM clarifying response into structured questions.
///
/// The LLM must emit a JSON object `{"questions": [...]}`. Any payload that
/// fails to match this schema — including freeform prose attempting to skip
/// straight to code edits — yields zero questions, forcing the gate to remain
/// closed. Unknown fields are ignored; malformed questions are dropped.
pub fn parse_clarifying_questions(payload: &str) -> Vec<ClarifyingQuestion> {
    let trimmed = payload.trim();
    // Reject payloads that don't look like a JSON object envelope.
    if !trimmed.starts_with('{') {
        return Vec::new();
    }
    let envelope: QuestionEnvelope = match serde_json::from_str(trimmed) {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };
    envelope
        .questions
        .into_iter()
        .filter(|q| !q.id.is_empty() && !q.prompt.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_question_envelope() {
        let payload = r#"{"questions":[{"id":"q1","prompt":"Which provider?","options":["openai","anthropic"],"allow_custom":true,"answer":null,"required":true}]}"#;
        let qs = parse_clarifying_questions(payload);
        assert_eq!(qs.len(), 1);
        assert_eq!(qs[0].id, "q1");
        assert!(qs[0].required);
        assert!(!qs[0].is_answered());
    }

    #[test]
    fn rejects_freeform_prose() {
        let payload = "I think we should just start editing src/main.rs directly.";
        let qs = parse_clarifying_questions(payload);
        assert!(qs.is_empty(), "prose must not yield questions");
    }

    #[test]
    fn rejects_malformed_json() {
        let qs = parse_clarifying_questions("{not json");
        assert!(qs.is_empty());
    }

    #[test]
    fn drops_questions_missing_id_or_prompt() {
        let payload = r#"{"questions":[{"id":"","prompt":"hi","options":[],"allow_custom":true,"answer":null,"required":true}]}"#;
        let qs = parse_clarifying_questions(payload);
        assert!(qs.is_empty());
    }

    #[test]
    fn select_option_and_custom_answer() {
        let mut q = ClarifyingQuestion::required("q1", "provider?");
        q.options = vec!["a".into(), "b".into()];
        assert!(q.select_option(1));
        assert_eq!(q.answer.as_deref(), Some("b"));
        assert!(!q.select_option(9));
        assert!(q.is_answered());
    }

    #[test]
    fn custom_answer_rejected_when_not_allowed() {
        let mut q = ClarifyingQuestion {
            id: "q1".into(),
            prompt: "p".into(),
            options: Vec::new(),
            allow_custom: false,
            answer: None,
            required: true,
        };
        assert!(!q.set_custom("custom"));
        assert!(!q.is_answered());
    }
}
