//! Duplicate-filename disambiguation for the tab bar.
//!
//! When two or more open tabs share the same basename (e.g. two `mod.rs` files
//! in different directories), each tab shows the shortest unique dimmed parent
//! path next to its basename (`mod.rs  view_split/` vs `mod.rs  theme/`).
//!
//! Pure and side-effect free so it is directly unit-testable.

use std::path::Path;

/// For each tab path, compute the shortest unique suffix of parent directory
/// components needed to distinguish tabs that share a basename.
///
/// Tabs whose basename is unique across all open tabs return `None` (no
/// disambiguation shown). Tabs sharing a basename return `Some(rel)` where
/// `rel` is the minimal set of trailing parent components that make the tab
/// unique, e.g. for `crates/meow-ui/src/editor.rs` and
/// `crates/meow-engine/src/editor.rs` both named `editor.rs`, the results are
/// `Some("meow-ui")` and `Some("meow-engine")`.
///
/// Paths are expected to be workspace-relative, using `/` separators.
pub fn disambiguate(paths: &[&Path]) -> Vec<Option<String>> {
    // Owned basenames so we can group without borrowing `paths` while we
    // compute results.
    let basenames: Vec<Option<String>> = paths
        .iter()
        .map(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
        })
        .collect();

    // Group indices by basename.
    use std::collections::HashMap;
    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, bn) in basenames.iter().enumerate() {
        if let Some(bn) = bn {
            groups.entry(bn.clone()).or_default().push(i);
        }
    }

    let mut result: Vec<Option<String>> = vec![None; paths.len()];

    for (_bn, indices) in groups {
        if indices.len() < 2 {
            continue; // unique basename — no disambiguation needed
        }
        for &i in &indices {
            let comps: Vec<&str> = paths[i]
                .components()
                .filter_map(|c| match c {
                    std::path::Component::Normal(s) => s.to_str(),
                    _ => None,
                })
                .collect();
            // The basename is the last component; parents are everything before.
            let parents = &comps[..comps.len().saturating_sub(1)];
            result[i] = Some(shortest_unique_parents(paths, &indices, i, parents));
        }
    }

    result
}

/// The parent components of `path` (basename excluded).
fn path_parents(path: &Path) -> Vec<&str> {
    let mut comps: Vec<&str> = path
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => s.to_str(),
            _ => None,
        })
        .collect();
    comps.pop(); // drop the basename
    comps
}

/// The shortest trailing slice of `parents` that distinguishes index `i` from
/// the other members of its basename group.
fn shortest_unique_parents(paths: &[&Path], group: &[usize], i: usize, parents: &[&str]) -> String {
    // Precompute the parents (basename excluded) for every member of the group.
    let group_parents: Vec<Vec<&str>> = group.iter().map(|&j| path_parents(paths[j])).collect();

    // Try taking the last `k` parent components, increasing k until unique
    // among the group (or we run out of parents, in which case fall back to
    // the full relative path).
    for k in 1..=parents.len() {
        let suffix = &parents[parents.len() - k..];
        let unique = group_parents
            .iter()
            .zip(group.iter())
            .all(|(gp, &j)| j == i || !gp.ends_with(suffix));
        if unique {
            return suffix.join("/");
        }
    }
    // Fallback: full workspace-relative path (parents + basename).
    paths[i]
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => s.to_str(),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_basenames_get_no_disambiguation() {
        let paths: Vec<&Path> = [
            Path::new("crates/meow-ui/src/editor.rs"),
            Path::new("crates/meow-ui/src/theme.rs"),
        ]
        .to_vec();
        let result = disambiguate(&paths);
        assert_eq!(result, vec![None, None]);
    }

    #[test]
    fn duplicate_basenames_get_shortest_unique_parent() {
        let paths: Vec<&Path> = [
            Path::new("crates/meow-ui/src/mod.rs"),
            Path::new("crates/meow-engine/src/mod.rs"),
            Path::new("crates/meow-core/src/mod.rs"),
        ]
        .to_vec();
        let result = disambiguate(&paths);
        assert_eq!(result[0], Some("meow-ui/src".to_string()));
        assert_eq!(result[1], Some("meow-engine/src".to_string()));
        assert_eq!(result[2], Some("meow-core/src".to_string()));
    }

    #[test]
    fn needs_deeper_parent_when_immediate_parent_collides() {
        let paths: Vec<&Path> = [Path::new("a/b/mod.rs"), Path::new("a/c/mod.rs")].to_vec();
        let result = disambiguate(&paths);
        assert_eq!(result[0], Some("b".to_string()));
        assert_eq!(result[1], Some("c".to_string()));
    }

    #[test]
    fn nested_duplicate_falls_back_to_full_path() {
        let paths: Vec<&Path> = [Path::new("mod.rs"), Path::new("mod.rs")].to_vec();
        let result = disambiguate(&paths);
        assert_eq!(
            result,
            vec![Some("mod.rs".to_string()), Some("mod.rs".to_string())]
        );
    }

    #[test]
    fn empty_input() {
        assert_eq!(disambiguate(&[]), vec![]);
    }
}
