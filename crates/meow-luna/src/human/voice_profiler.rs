//! Deterministic voice profiling for the Human voice engine.
//!
//! Computes stylometrics from the user's personal writing and assembles an
//! explicit, human-readable Voice Skill (`human-voice.md`) that the reply
//! drafter applies. Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use crate::human::corpus::CorpusEntry;

/// Measured style characteristics of the user's writing.
#[derive(Debug, Clone, Default)]
pub struct Stylometrics {
    /// Average words per sentence.
    pub avg_sentence_length: f32,
    /// Fraction of tokens that are contractions (don't, can't, …).
    pub contraction_rate: f32,
    /// Fraction of sentences ending in `!`.
    pub exclamation_rate: f32,
    /// Fraction of sentences ending in `?`.
    pub question_rate: f32,
    /// Detected greeting phrases (Hi, Hey, Hello, …).
    pub greetings: Vec<String>,
    /// Detected sign-off phrases (Thanks, Best, Cheers, …).
    pub signoffs: Vec<String>,
    /// Frequently recurring phrases (2-3 word bigrams/trigrams).
    pub common_phrases: Vec<String>,
    /// Whether writing uses Obsidian `[[wikilinks]]`.
    pub uses_wikilinks: bool,
    /// Whether writing uses bullet lists.
    pub uses_bullets: bool,
    /// Whether writing uses bold/italic markdown.
    pub uses_emphasis: bool,
}

/// Contraction suffixes/words detected heuristically.
const CONTRACTIONS: &[&str] = &[
    "n't", "’t", "'re", "'ve", "'ll", "'d", "'s", "don't", "can't", "won't", "it's", "i'm",
    "you're", "we're", "they're", "i've", "you've", "we've", "they've", "i'll", "you'll", "he'll",
    "she'll", "it'll", "we'll", "they'll", "i'd", "you'd", "he'd", "she'd", "we'd", "they'd",
];

/// Greeting hints.
const GREETING_HINTS: &[&str] = &[
    "hi ",
    "hey ",
    "hello ",
    "greetings ",
    "morning ",
    "afternoon ",
];

/// Sign-off hints.
const SIGNOFF_HINTS: &[&str] = &[
    "thanks",
    "thank you",
    "best",
    "cheers",
    "regards",
    "sincerely",
    "take care",
    "talk soon",
    "cheers,",
    "best,",
    "thanks,",
];

/// Compute stylometrics from redacted corpus entries.
pub fn compute_stylometrics(entries: &[CorpusEntry]) -> Stylometrics {
    let mut stats = Stylometrics::default();
    if entries.is_empty() {
        return stats;
    }
    let all_text: String = entries
        .iter()
        .map(|e| e.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let text = all_text.as_str();
    stats.uses_wikilinks = text.contains("[[");
    stats.uses_bullets = text
        .lines()
        .any(|l| l.trim_start().starts_with("- ") || l.trim_start().starts_with("* "));
    stats.uses_emphasis =
        text.contains("**") || text.contains("__") || text.contains("*") && text.contains('*');

    let sentences: Vec<&str> = split_sentences(text);
    if !sentences.is_empty() {
        let total_words: usize = sentences.iter().map(|s| count_words(s)).sum();
        stats.avg_sentence_length = total_words as f32 / sentences.len() as f32;
        let exclaim: usize = sentences
            .iter()
            .filter(|s| s.trim_end().ends_with('!'))
            .count();
        let question: usize = sentences
            .iter()
            .filter(|s| s.trim_end().ends_with('?'))
            .count();
        stats.exclamation_rate = exclaim as f32 / sentences.len() as f32;
        stats.question_rate = question as f32 / sentences.len() as f32;
    }

    let tokens: Vec<&str> = text.split_whitespace().collect();
    if !tokens.is_empty() {
        let contractions: usize = tokens.iter().filter(|t| is_contraction(t)).count();
        stats.contraction_rate = contractions as f32 / tokens.len() as f32;
    }

    stats.greetings = detect_phrases(text, GREETING_HINTS);
    stats.signoffs = detect_phrases(text, SIGNOFF_HINTS);
    stats.common_phrases = common_phrases(text);
    stats
}

/// Split text into sentences on `.`, `!`, `?` (respecting simple abbreviations lightly).
fn split_sentences(text: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    let mut start = 0;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '.' || c == '!' || c == '?' {
            let mut end = i + 1;
            let sentence = &text[start..end];
            if sentence.trim().len() > 2 {
                out.push(sentence.trim());
            }
            // skip following whitespace
            while end < chars.len() && chars[end].is_whitespace() {
                end += 1;
            }
            start = end;
            i = end;
        } else {
            i += 1;
        }
    }
    let remainder = text[start..].trim();
    if !remainder.is_empty() {
        out.push(remainder);
    }
    out
}

fn count_words(s: &str) -> usize {
    s.split_whitespace().count()
}

fn is_contraction(token: &str) -> bool {
    let lowered = token.to_lowercase();
    let t = lowered.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
    CONTRACTIONS.iter().any(|c| t.contains(c)) || t.contains("'") || t.contains("’")
}

fn detect_phrases(text: &str, hints: &[&str]) -> Vec<String> {
    let low = text.to_lowercase();
    let mut found: Vec<String> = Vec::new();
    for h in hints {
        if low.contains(h) && !found.iter().any(|f| f == h) {
            found.push(h.trim().to_string());
        }
    }
    found
}

/// Frequent 2-word phrases (bigrams) appearing at least twice.
fn common_phrases(text: &str) -> Vec<String> {
    let tokens: Vec<&str> = text
        .split_whitespace()
        .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|t| !t.is_empty())
        .collect();
    let mut counts: std::collections::HashMap<(&str, &str), usize> =
        std::collections::HashMap::new();
    for w in tokens.windows(2) {
        if w[0].len() > 2 && w[1].len() > 2 {
            *counts.entry((w[0], w[1])).or_insert(0) += 1;
        }
    }
    let mut phrases: Vec<(&str, &str, usize)> = counts
        .into_iter()
        .filter(|(_, c)| *c >= 2)
        .map(|((a, b), c)| (a, b, c))
        .collect();
    phrases.sort_by_key(|p| std::cmp::Reverse(p.2));
    phrases
        .into_iter()
        .take(8)
        .map(|(a, b, _)| format!("{a} {b}"))
        .collect()
}

/// Assemble an explicit Voice Skill document from stylometrics + sample
/// excerpts. This is the deterministic half of the synthesis pass; the
/// resulting text is written to `~/.config/meow/skills/human-voice.md`.
pub fn generate_voice_skill(style: &Stylometrics, excerpts: &[&str]) -> String {
    let mut out = String::new();
    out.push_str("# Human Voice Skill\n\n");
    out.push_str(
        "> Learned from your personal writing. Edit this file directly to refine your voice.\n\n",
    );
    out.push_str("## Style profile\n\n");
    out.push_str(&format!(
        "- Average sentence length: {:.1} words\n",
        style.avg_sentence_length
    ));
    out.push_str(&format!(
        "- Contraction rate: {:.0}%\n",
        style.contraction_rate * 100.0
    ));
    out.push_str(&format!(
        "- Exclamation rate: {:.0}%\n",
        style.exclamation_rate * 100.0
    ));
    out.push_str(&format!(
        "- Question rate: {:.0}%\n",
        style.question_rate * 100.0
    ));
    if !style.greetings.is_empty() {
        out.push_str(&format!("- Greetings: {}\n", style.greetings.join(", ")));
    }
    if !style.signoffs.is_empty() {
        out.push_str(&format!("- Sign-offs: {}\n", style.signoffs.join(", ")));
    }
    if !style.common_phrases.is_empty() {
        out.push_str(&format!(
            "- Common phrases: {}\n",
            style.common_phrases.join(", ")
        ));
    }
    out.push_str(&format!("- Uses [[wikilinks]]: {}\n", style.uses_wikilinks));
    out.push_str(&format!("- Uses bullets: {}\n", style.uses_bullets));
    out.push_str(&format!("- Uses emphasis: {}\n", style.uses_emphasis));

    out.push_str("\n## Voice rules (never break)\n\n");
    out.push_str("- Write like a person, not an assistant. No \"As an AI language model\".\n");
    out.push_str("- Never use AI clichés or corporate fluff: \"delve\", \"tapestry\", \"beacon\", \"comprehensive\", \"leverage\", \"game-changer\", \"in today's fast-paced world\", \"robust solution\", \"seamless integration\".\n");
    out.push_str("- Keep sentences short and direct. Prefer contractions (`don't`, `can't`) when your natural rate is high.\n");
    out.push_str("- Greet and sign off the way you naturally do.\n");
    out.push_str(
        "- Be specific; avoid vague praise. Reference concrete files, lines, and decisions.\n",
    );
    out.push_str("- Never auto-post: every draft is editable before you copy or send.\n");

    if !excerpts.is_empty() {
        out.push_str("\n## Representative excerpts\n\n");
        for (i, e) in excerpts.iter().enumerate() {
            out.push_str(&format!("### Excerpt {}\n\n{}\n\n", i + 1, e));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_stylometrics() {
        let entries = vec![CorpusEntry {
            path: std::path::PathBuf::from("a.md"),
            content: "Hi there! How's it going? I don't know. Thanks,\\nAlice".to_string(),
            kind: Default::default(),
        }];
        let style = compute_stylometrics(&entries);
        assert!(style.avg_sentence_length > 0.0);
        assert!(style.contraction_rate > 0.0);
        assert!(style.exclamation_rate > 0.0);
        assert!(style.question_rate > 0.0);
        assert!(style.greetings.contains(&"hi".to_string()));
        assert!(style.signoffs.contains(&"thanks".to_string()));
    }

    #[test]
    fn generate_voice_skill_includes_rules() {
        let style = Stylometrics::default();
        let skill = generate_voice_skill(&style, &[]);
        assert!(skill.contains("Never use AI clichés"));
        assert!(skill.contains("Human Voice Skill"));
    }
}
