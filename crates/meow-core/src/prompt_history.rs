//! Pure-Rust prompt history for the Luna composer.
//!
//! Stores up to 50 recent non-empty submitted prompts, deduplicating
//! consecutive identical entries. Supports Up/Down navigation that preserves
//! the user's in-progress draft. Zero dependencies — pure Rust so it can be
//! unit-tested directly from `meow-core`.

/// History of submitted prompts for Up/Down navigation in the Luna composer.
#[derive(Debug, Clone, Default)]
pub struct PromptHistory {
    /// Submitted prompts, oldest first. Capped at 50 entries.
    entries: Vec<String>,
    /// Index into `entries` of the entry currently shown while navigating, or
    /// `None` when showing the live input / draft.
    pos: Option<usize>,
    /// The in-progress draft saved the first time `Up` is pressed, restored
    /// when `Down` runs past the newest entry.
    draft: Option<String>,
}

const MAX_ENTRIES: usize = 50;

impl PromptHistory {
    /// Push a recently submitted prompt. Empty prompts are ignored and
    /// consecutive identical entries are deduplicated.
    pub fn push(&mut self, prompt: String) {
        let trimmed = prompt.trim();
        if trimmed.is_empty() {
            return;
        }
        if self.entries.last() == Some(&prompt) {
            return;
        }
        self.entries.push(prompt);
        if self.entries.len() > MAX_ENTRIES {
            self.entries.remove(0);
        }
        // A new submission ends any in-progress navigation.
        self.pos = None;
        self.draft = None;
    }

    /// Navigate one step back through history.
    ///
    /// The first call preserves `current_input` as the draft. Subsequent calls
    /// walk toward older entries. Returns the entry to show, or `None` when
    /// the history is empty.
    pub fn navigate_up(&mut self, current_input: &str) -> Option<String> {
        if self.entries.is_empty() {
            return None;
        }
        if self.draft.is_none() {
            self.draft = Some(current_input.to_string());
        }
        let last = self.entries.len() - 1;
        self.pos = Some(match self.pos {
            None => last,
            Some(p) if p > 0 => p - 1,
            Some(p) => p,
        });
        let p = self.pos?;
        Some(self.entries[p].clone())
    }

    /// Navigate one step forward through history.
    ///
    /// Returns the entry to show. When run past the newest entry, restores the
    /// saved draft (or clears navigation). Returns `None` when not navigating.
    pub fn navigate_down(&mut self) -> Option<String> {
        let mut p = self.pos?;
        p = p.saturating_add(1);
        if p >= self.entries.len() {
            // Past the newest entry: restore the draft and end navigation.
            self.pos = None;
            return self.draft.take();
        }
        self.pos = Some(p);
        Some(self.entries[p].clone())
    }

    /// End any in-progress Up/Down navigation and discard the saved draft.
    pub fn reset_navigation(&mut self) {
        self.pos = None;
        self.draft = None;
    }

    /// Number of stored entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether any entries are stored.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_history_returns_none() {
        let mut h = PromptHistory::default();
        assert!(h.navigate_up("draft").is_none());
        assert!(h.navigate_down().is_none());
    }

    #[test]
    fn push_and_navigate_up_down() {
        let mut h = PromptHistory::default();
        h.push("first".to_string());
        h.push("second".to_string());
        h.push("third".to_string());

        // First Up preserves the draft and shows the newest entry.
        assert_eq!(h.navigate_up("my draft"), Some("third".to_string()));
        // Walk toward older entries.
        assert_eq!(h.navigate_up("my draft"), Some("second".to_string()));
        assert_eq!(h.navigate_up("my draft"), Some("first".to_string()));
        // Clamp at the oldest entry.
        assert_eq!(h.navigate_up("my draft"), Some("first".to_string()));
    }

    #[test]
    fn down_restores_draft_past_newest() {
        let mut h = PromptHistory::default();
        h.push("one".to_string());
        h.push("two".to_string());

        assert_eq!(h.navigate_up("draft"), Some("two".to_string()));
        assert_eq!(h.navigate_up("draft"), Some("one".to_string()));
        // One more Down returns the newest, then the next Down restores draft.
        assert_eq!(h.navigate_down(), Some("two".to_string()));
        assert_eq!(h.navigate_down(), Some("draft".to_string()));
        // Navigation ended.
        assert_eq!(h.navigate_down(), None);
    }

    #[test]
    fn consecutive_duplicates_are_deduplicated() {
        let mut h = PromptHistory::default();
        h.push("same".to_string());
        h.push("same".to_string());
        h.push("same".to_string());
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn empty_prompt_is_ignored() {
        let mut h = PromptHistory::default();
        h.push("".to_string());
        h.push("   ".to_string());
        assert!(h.is_empty());
    }

    #[test]
    fn cap_is_respected() {
        let mut h = PromptHistory::default();
        for i in 0..60 {
            h.push(format!("prompt {i}"));
        }
        assert_eq!(h.len(), MAX_ENTRIES);
        assert_eq!(h.navigate_up("x"), Some("prompt 59".to_string()));
    }

    #[test]
    fn new_submission_ends_navigation() {
        let mut h = PromptHistory::default();
        h.push("one".to_string());
        h.push("two".to_string());
        let _ = h.navigate_up("draft");
        h.push("three".to_string());
        // Navigation reset; Up shows newest again.
        assert_eq!(h.navigate_up("draft"), Some("three".to_string()));
    }

    #[test]
    fn reset_navigation_clears_state() {
        let mut h = PromptHistory::default();
        h.push("one".to_string());
        let _ = h.navigate_up("draft");
        h.reset_navigation();
        assert_eq!(h.navigate_down(), None);
    }
}
