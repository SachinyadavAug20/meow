//! Sensitive-file AI context shield.
//!
//! Pure, dependency-free matcher that blocks sensitive paths from being
//! attached to outbound AI context. Reads an optional workspace `.meowignore`
//! (gitignore-style patterns) in addition to built-in sensitive-path patterns.
//! Never auto-creates `.meow/` or `.meowignore`; only reads what already
//! exists.

pub mod gate;
pub mod policy;

use std::path::Path;

/// Built-in sensitive path patterns blocked by default from AI context.
pub const DEFAULT_SENSITIVE_PATTERNS: &[&str] = &[
    ".env",
    ".env.local",
    ".env.development",
    ".env.production",
    ".env.staging",
    "*.pem",
    "*.key",
    "*.p12",
    "*.pfx",
    "id_rsa",
    "id_ed25519",
    "credentials.json",
    "*secret*",
    "*_secret*",
    "*credentials*",
];

/// Workspace-root file: user-maintained gitignore-style patterns.
const MEOWIGNORE: &str = ".meowignore";

/// Result of a shield check: `None` = allowed, `Some(name)` = blocked with the
/// triggering file name for a crisp muted notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocked {
    pub name: String,
}

/// The AI context shield: default sensitive patterns + optional `.meowignore`.
#[derive(Debug, Clone, Default)]
pub struct ContextShield {
    patterns: Vec<String>,
}

impl ContextShield {
    /// Create a shield with only the built-in sensitive patterns.
    pub fn new() -> Self {
        Self {
            patterns: DEFAULT_SENSITIVE_PATTERNS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
        }
    }

    /// Load `.meowignore` from `root` (if present) and merge its patterns with
    /// the built-in sensitive set. Missing or unreadable file is a no-op.
    pub fn load(root: &Path) -> Self {
        let mut shield = Self::new();
        let ignore_path = root.join(MEOWIGNORE);
        let Ok(contents) = std::fs::read_to_string(&ignore_path) else {
            return shield;
        };
        for line in contents.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let pat = line.strip_prefix('/').unwrap_or(line);
            if !pat.is_empty() {
                shield.patterns.push(pat.to_string());
            }
        }
        shield
    }

    /// Return `Some(Blocked)` if `path` matches any sensitive/ignore pattern,
    /// else `None`.
    pub fn is_blocked(&self, path: &Path) -> Option<Blocked> {
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let full = path.to_string_lossy();
        for pat in &self.patterns {
            if matches_pattern(pat, file_name, &full) {
                return Some(Blocked {
                    name: file_name.to_string(),
                });
            }
        }
        None
    }
}

/// Match a single pattern against a file name and full path.
fn matches_pattern(pat: &str, file_name: &str, full: &str) -> bool {
    let pat = pat.trim();
    if let Some(suffix) = pat.strip_prefix('*') {
        return file_name.ends_with(suffix) || full.ends_with(suffix);
    }
    // Exact name match, component match, or `/pat/` directory match.
    if file_name == pat || full == pat {
        return true;
    }
    if full.contains(&format!("/{pat}/")) || full.ends_with(&format!("/{pat}")) {
        return true;
    }
    // Glob middle-star: `*.key`, `*secret*` handled by prefix/suffix split.
    if let Some((pre, post)) = pat.split_once('*') {
        if pre.is_empty() && post.is_empty() {
            return true;
        }
        if pre.is_empty() {
            return file_name.ends_with(post) || full.ends_with(post);
        }
        if post.is_empty() {
            return file_name.starts_with(pre) || full.starts_with(pre);
        }
        return file_name.starts_with(pre) && file_name.ends_with(post);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn blocks_dotenv_and_variants() {
        let s = ContextShield::new();
        assert!(s.is_blocked(&p(".env")).is_some());
        assert!(s.is_blocked(&p(".env.local")).is_some());
        assert!(s.is_blocked(&p("app/.env.production")).is_some());
        assert!(s.is_blocked(&p("config/.env.development")).is_some());
    }

    #[test]
    fn blocks_key_and_pem_files() {
        let s = ContextShield::new();
        assert!(s.is_blocked(&p("server.key")).is_some());
        assert!(s.is_blocked(&p("cert.pem")).is_some());
        assert!(s.is_blocked(&p("id_rsa")).is_some());
        assert!(s.is_blocked(&p("id_ed25519")).is_some());
        assert!(s.is_blocked(&p("credentials.json")).is_some());
        assert!(s.is_blocked(&p("my_secret.key")).is_some());
    }

    #[test]
    fn allows_normal_source_files() {
        let s = ContextShield::new();
        assert!(s.is_blocked(&p("src/main.rs")).is_none());
        assert!(s.is_blocked(&p("lib.rs")).is_none());
        assert!(s.is_blocked(&p("README.md")).is_none());
        assert!(s.is_blocked(&p("Cargo.toml")).is_none());
    }

    #[test]
    fn loads_meowignore_patterns() {
        let dir = std::env::temp_dir().join(format!("meow-shield-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(".meowignore"),
            "*.internal.key\n# comment\n\nsecrets/\n",
        )
        .unwrap();
        let s = ContextShield::load(&dir);
        assert!(s.is_blocked(&p("db.internal.key")).is_some());
        assert!(s.is_blocked(&p("secrets/id_rsa")).is_some());
        assert!(s.is_blocked(&p("src/main.rs")).is_none());
    }
}
