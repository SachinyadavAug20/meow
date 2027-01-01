//! Conflict detection for user keymap overrides.

use crate::keymap_user::UserBinding;

/// Detect any duplicate `(context, key)` collisions among bindings.
///
/// Returns a vector of `(context, key)` pairs that appear more than once,
/// sorted and deduplicated.
pub fn detect_conflicts(bindings: &[UserBinding]) -> Vec<(String, String)> {
    use std::collections::HashMap;
    let mut counts: HashMap<(String, String), usize> = HashMap::new();
    for b in bindings {
        *counts
            .entry((b.context.clone(), b.key.clone()))
            .or_insert(0) += 1;
    }
    let mut conflicts: Vec<(String, String)> = counts
        .into_iter()
        .filter(|(_, c)| *c > 1)
        .map(|((ctx, key), _)| (ctx, key))
        .collect();
    conflicts.sort();
    conflicts.dedup();
    conflicts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(key: &str, ctx: &str) -> UserBinding {
        UserBinding {
            key: key.to_string(),
            action: "Some Action".to_string(),
            context: ctx.to_string(),
        }
    }

    #[test]
    fn no_conflicts_when_all_unique() {
        let bindings = vec![b("Ctrl+P", "global"), b("gd", "normal"), b("gd", "insert")];
        assert!(detect_conflicts(&bindings).is_empty());
    }

    #[test]
    fn duplicate_same_context_and_key_is_conflict() {
        let bindings = vec![b("Ctrl+P", "global"), b("Ctrl+P", "global")];
        let conflicts = detect_conflicts(&bindings);
        assert_eq!(
            conflicts,
            vec![("global".to_string(), "Ctrl+P".to_string())]
        );
    }

    #[test]
    fn same_key_different_context_is_not_conflict() {
        let bindings = vec![b("gd", "normal"), b("gd", "insert")];
        assert!(detect_conflicts(&bindings).is_empty());
    }

    #[test]
    fn multiple_conflicts_sorted_and_deduped() {
        let bindings = vec![
            b("gd", "normal"),
            b("gd", "normal"),
            b("Ctrl+P", "global"),
            b("Ctrl+P", "global"),
        ];
        let conflicts = detect_conflicts(&bindings);
        assert_eq!(conflicts.len(), 2);
        assert!(conflicts.contains(&("global".to_string(), "Ctrl+P".to_string())));
        assert!(conflicts.contains(&("normal".to_string(), "gd".to_string())));
    }

    #[test]
    fn empty_bindings_no_conflicts() {
        assert!(detect_conflicts(&[]).is_empty());
    }
}
