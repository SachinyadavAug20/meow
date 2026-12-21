//! Domain scopes and role-based path ownership for multi-agent orchestration.
//!
//! `AgentRole` classifies a worker (`Ui`, `Backend`, `Lsp`, `Infra`, `Tests`,
//! `Custom`). `DomainPolicy` owns glob-based path rules (e.g. `Ui` owns
//! `crates/meow-ui/**`). `check_overlap` runs before workers launch and
//! refuses to schedule two plan nodes in parallel if their `allowed_paths`
//! intersect, automatically serializing overlapping nodes.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use crate::control::plan_graph::PlanNode;
use std::path::Path;

/// Role of a domain-specialized worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AgentRole {
    #[default]
    Ui,
    Backend,
    Lsp,
    Infra,
    Tests,
}

impl AgentRole {
    /// Short badge label rendered in the Agents tab.
    pub fn label(self) -> &'static str {
        match self {
            AgentRole::Ui => "UI",
            AgentRole::Backend => "ENGINE",
            AgentRole::Lsp => "LSP",
            AgentRole::Infra => "INFRA",
            AgentRole::Tests => "TESTS",
        }
    }

    /// Color hint for the badge chip.
    pub fn chip_color(self) -> u32 {
        match self {
            AgentRole::Ui => 0xA6F0C6,      // Mint
            AgentRole::Backend => 0x929BAA, // Slate
            AgentRole::Lsp => 0x73DACA,     // Teal
            AgentRole::Infra => 0xF1F4F8,   // Off-white
            AgentRole::Tests => 0xC0CAF5,   // Periwinkle
        }
    }
}

/// A single ownership rule: `role` is responsible for paths matching `glob`.
#[derive(Debug, Clone)]
pub struct DomainRule {
    pub role: AgentRole,
    /// Glob pattern, e.g. `crates/meow-ui/**` or `scripts/**`.
    pub glob: String,
}

impl DomainRule {
    pub fn new(role: AgentRole, glob: impl Into<String>) -> Self {
        Self {
            role,
            glob: glob.into(),
        }
    }

    /// Return `true` if `path` matches this glob. Supports `**` (matches
    /// anything including `/`), `*` (matches anything except `/`), and `?`
    /// (single char except `/`). Case-sensitive.
    pub fn matches(&self, path: &Path) -> bool {
        match_glob(&self.glob, path)
    }
}

/// Deterministic path-ownership policy.
#[derive(Debug, Clone, Default)]
pub struct DomainPolicy {
    rules: Vec<DomainRule>,
}

impl DomainPolicy {
    /// Construct an empty policy.
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Add an ownership rule.
    pub fn add_rule(&mut self, role: AgentRole, glob: impl Into<String>) {
        self.rules.push(DomainRule::new(role, glob));
    }

    /// Return `true` if `role` owns `path` per any rule.
    pub fn owns(&self, role: AgentRole, path: &Path) -> bool {
        self.rules.iter().any(|r| r.role == role && r.matches(path))
    }

    /// Return the role that owns `path`, or `None` if no rule matches.
    pub fn owner_of(&self, path: &Path) -> Option<AgentRole> {
        self.rules
            .iter()
            .find_map(|r| if r.matches(path) { Some(r.role) } else { None })
    }

    /// The built-in default policy for the meow workspace.
    pub fn default_policy() -> Self {
        let mut p = Self::new();
        p.add_rule(AgentRole::Ui, "crates/meow-ui/**");
        p.add_rule(AgentRole::Backend, "crates/meow-core/**");
        p.add_rule(AgentRole::Backend, "crates/meow-engine/**");
        p.add_rule(AgentRole::Lsp, "crates/meow-lsp/**");
        p.add_rule(AgentRole::Infra, "scripts/**");
        p.add_rule(AgentRole::Infra, ".github/**");
        p.add_rule(AgentRole::Tests, "crates/meow-luna/tests/**");
        p
    }
}

/// A detected overlap between two plan nodes' allowed scopes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlapConflict {
    pub node_a: String,
    pub node_b: String,
    pub shared_path: String,
}

/// Deterministic overlap check: returns `Err(OverlapConflict)` if any two
/// nodes' `allowed_paths` intersect, otherwise `Ok(())`. Call this before
/// launching workers so overlapping nodes are serialized.
pub fn check_overlap(nodes: &[PlanNode]) -> Result<(), OverlapConflict> {
    for i in 0..nodes.len() {
        for j in i + 1..nodes.len() {
            let a = &nodes[i];
            let b = &nodes[j];
            for pa in &a.allowed_paths {
                for pb in &b.allowed_paths {
                    if path_overlaps(pa, pb) {
                        return Err(OverlapConflict {
                            node_a: a.id.clone(),
                            node_b: b.id.clone(),
                            shared_path: pa.clone(),
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

/// Return `true` if two path-prefix strings overlap (one is a prefix of the
/// other, or they share a common directory ancestor).
///
/// Glob patterns ending in `**` are treated as directory prefixes (the
/// `**` matches anything beneath that directory).
fn path_overlaps(a: &str, b: &str) -> bool {
    let a = glob_prefix(a.trim_end_matches('/'));
    let b = glob_prefix(b.trim_end_matches('/'));
    // One is a prefix of the other.
    if a.starts_with(b) || b.starts_with(a) {
        return true;
    }
    // Find the common character prefix and check whether it ends at a
    // directory boundary (`/`), meaning both paths share a parent directory.
    let mut common = 0usize;
    for (ca, cb) in a.chars().zip(b.chars()) {
        if ca != cb {
            break;
        }
        common += ca.len_utf8();
    }
    // The common prefix ends at a directory boundary if the next byte in
    // either string is `/`.
    common > 0 && a.as_bytes().get(common) == Some(&b'/')
        || common > 0 && b.as_bytes().get(common) == Some(&b'/')
}

/// Strip a trailing `/**` from a glob pattern, turning it into a directory
/// prefix. `crates/meow-ui/**` becomes `crates/meow-ui`.
fn glob_prefix(path: &str) -> &str {
    path.strip_suffix("/**").unwrap_or(path)
}

/// Simple glob matcher. `**` matches anything (incl. `/`), `*` matches
/// anything except `/`, `?` matches a single char except `/`.
fn match_glob(glob: &str, path: &Path) -> bool {
    let path_str = path.to_string_lossy();
    match_glob_str(glob, &path_str)
}

fn match_glob_str(glob: &str, s: &str) -> bool {
    if glob.is_empty() {
        return s.is_empty();
    }
    // Handle `**`: matches zero or more characters (including `/`).
    if let Some(rest) = glob.strip_prefix("**") {
        if rest.is_empty() {
            return true; // `**` at end matches everything remaining
        }
        for k in 0..=s.len() {
            if match_glob_str(rest, &s[k..]) {
                return true;
            }
        }
        return false;
    }
    // Handle `*`: matches zero or more characters except `/`.
    if let Some(rest) = glob.strip_prefix('*') {
        for k in 0..=s.len() {
            let seg = &s[..k];
            if seg.contains('/') {
                break;
            }
            if match_glob_str(rest, &s[k..]) {
                return true;
            }
        }
        return false;
    }
    // Handle `?`: matches a single character except `/`.
    if let Some(rest) = glob.strip_prefix('?') {
        let mut chars = s.chars();
        match chars.next() {
            Some(c) if c != '/' => return match_glob_str(rest, chars.as_str()),
            _ => return false,
        }
    }
    // Literal character match.
    let (g_first, g_rest) = glob.split_at(1);
    if g_first.is_empty() {
        return match_glob_str(g_rest, s);
    }
    let (s_first, s_rest) = s.split_at(1.min(s.len()));
    if g_first == s_first {
        match_glob_str(g_rest, s_rest)
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_ownership() {
        let p = DomainPolicy::default_policy();
        assert!(p.owns(AgentRole::Ui, Path::new("crates/meow-ui/src/dock.rs")));
        assert!(!p.owns(AgentRole::Ui, Path::new("crates/meow-lsp/src/transport.rs")));
        assert!(p.owns(
            AgentRole::Backend,
            Path::new("crates/meow-engine/src/lib.rs")
        ));
        assert!(p.owns(AgentRole::Infra, Path::new("scripts/qa.sh")));
        assert!(p.owns(AgentRole::Infra, Path::new(".github/workflows/ci.yml")));
        assert_eq!(
            p.owner_of(Path::new("crates/meow-ui/src/view.rs")),
            Some(AgentRole::Ui)
        );
        assert_eq!(
            p.owner_of(Path::new("crates/meow-lsp/src/client.rs")),
            Some(AgentRole::Lsp)
        );
        assert_eq!(p.owner_of(Path::new("README.md")), None);
    }

    #[test]
    fn glob_matching() {
        let rule = DomainRule::new(AgentRole::Ui, "crates/meow-ui/**");
        assert!(rule.matches(Path::new("crates/meow-ui/src/dock.rs")));
        assert!(rule.matches(Path::new("crates/meow-ui/a/b/c.rs")));
        assert!(!rule.matches(Path::new("crates/meow-ux/src/dock.rs")));
        let rule2 = DomainRule::new(AgentRole::Tests, "crates/*/tests/*.rs");
        assert!(rule2.matches(Path::new("crates/meow-luna/tests/x.rs")));
        assert!(!rule2.matches(Path::new("crates/meow-luna/src/x.rs")));
    }

    #[test]
    fn check_overlap_serializes_conflicting_nodes() {
        let a = PlanNode::new("a", "A", vec!["crates/meow-ui/src/dock.rs".into()], vec![]);
        let b = PlanNode::new("b", "B", vec!["crates/meow-ui/src/dock.rs".into()], vec![]);
        assert!(check_overlap(&[a, b]).is_err());
    }

    #[test]
    fn check_overlap_allows_disjoint_nodes() {
        let a = PlanNode::new("a", "A", vec!["crates/meow-ui/src/dock.rs".into()], vec![]);
        let b = PlanNode::new(
            "b",
            "B",
            vec!["crates/meow-lsp/src/transport.rs".into()],
            vec![],
        );
        assert!(check_overlap(&[a, b]).is_ok());
    }

    #[test]
    fn check_overlap_prefix_conflict() {
        let a = PlanNode::new("a", "A", vec!["crates/meow-ui/**".into()], vec![]);
        let b = PlanNode::new("b", "B", vec!["crates/meow-ui/src/dock.rs".into()], vec![]);
        assert!(check_overlap(&[a, b]).is_err());
    }
}
