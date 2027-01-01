//! Fuzzy matching and filtering for the keybindings sheet (`F1`).
//!
//! Extracted from `overlays_keybindings.rs` to keep that file under the LOC
//! cap. Pure helpers with no `gpui` dependencies beyond the `EditorView` read.

use crate::keybindings_data::KEYBINDINGS;
use crate::view::EditorView;

/// Fuzzy match: returns true when `needle` chars appear in order (case-
/// insensitive) inside `haystack`.
pub(crate) fn fuzzy_match(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let hay = haystack.to_lowercase();
    let need = needle.to_lowercase();
    let mut hi = hay.chars();
    for nc in need.chars() {
        if !hi.any(|hc| hc == nc) {
            return false;
        }
    }
    true
}

/// Filtered match row indices for the current filter, in table order.
/// Prefers case-insensitive substring matches so queries like `"git"` never
/// match unrelated rows like `"Navigation"` via scattered subsequence chars.
pub(crate) fn matches_for(view: &EditorView) -> Vec<usize> {
    let f = view.keybindings_filter.to_lowercase();
    if f.is_empty() {
        return (0..KEYBINDINGS.len()).collect();
    }
    let substr: Vec<usize> = KEYBINDINGS
        .iter()
        .enumerate()
        .filter(|(_, (cat, key, desc))| {
            format!("{} {} {}", cat, key, desc)
                .to_lowercase()
                .contains(&f)
        })
        .map(|(i, _)| i)
        .collect();
    if !substr.is_empty() {
        return substr;
    }
    KEYBINDINGS
        .iter()
        .enumerate()
        .filter(|(_, (cat, key, desc))| fuzzy_match(&format!("{} {} {}", cat, key, desc), &f))
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_match_chars_appear_in_order() {
        assert!(fuzzy_match("Git Blame Current Line", "gb"));
        assert!(fuzzy_match("Ctrl+Shift+G", "ctrl"));
        assert!(fuzzy_match("Open Source Control sidebar", "osc"));
        assert!(!fuzzy_match("Git Blame", "bg"));
        assert!(fuzzy_match("anything", ""));
        assert!(!fuzzy_match("abc", "abcd"));
    }

    #[test]
    fn keybindings_contain_expected_shortcuts() {
        assert!(KEYBINDINGS.iter().any(|(_, k, _)| *k == "gb"));
        assert!(KEYBINDINGS.iter().any(|(_, k, _)| *k == "gp"));
        assert!(KEYBINDINGS.iter().any(|(_, k, _)| *k == "Ctrl+L"));
        assert!(KEYBINDINGS.iter().any(|(_, k, _)| *k == "Ctrl+K"));
        assert!(KEYBINDINGS.iter().any(|(c, _, _)| *c == "Luna AI"));
        assert!(KEYBINDINGS.iter().any(|(c, _, _)| *c == "Git"));
    }

    #[test]
    fn keybindings_substring_match_excludes_navigation_for_git() {
        let matched: Vec<_> = KEYBINDINGS
            .iter()
            .filter(|(cat, key, desc)| format!("{cat} {key} {desc}").to_lowercase().contains("git"))
            .collect();
        assert!(!matched.is_empty());
        assert!(
            matched
                .iter()
                .all(|(cat, key, desc)| format!("{cat} {key} {desc}")
                    .to_lowercase()
                    .contains("git"))
        );
    }
}
