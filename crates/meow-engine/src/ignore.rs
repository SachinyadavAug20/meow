//! `.meow/ignore` support — gitignore-style patterns respected by the File
//! Explorer, Fuzzy Finder, and Live Grep (all of which read `Workspace::file_tree`).
//!
//! This is a small, dependency-free subset: blank lines and `#` comments are
//! ignored; a pattern matching any path component excludes that file/dir; a
//! trailing `*` matches a suffix.

use std::path::Path;

/// A set of ignore patterns loaded from `<workspace>/.meow/ignore`.
#[derive(Debug, Clone, Default)]
pub struct IgnoreFilter {
    patterns: Vec<String>,
}

impl IgnoreFilter {
    /// Create an empty filter (nothing ignored).
    pub fn new() -> Self {
        Self::default()
    }

    /// Load patterns from a `.meow/ignore` file. Missing or unreadable files
    /// yield an empty filter (never panics).
    pub fn load(path: &Path) -> Self {
        let mut patterns = Vec::new();
        let Ok(contents) = std::fs::read_to_string(path) else {
            return Self::new();
        };
        for line in contents.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let pat = line.strip_prefix('/').unwrap_or(line).to_string();
            if !pat.is_empty() {
                patterns.push(pat);
            }
        }
        Self { patterns }
    }

    /// Return `true` if `path` should be excluded.
    pub fn is_ignored(&self, path: &Path) -> bool {
        if self.patterns.is_empty() {
            return false;
        }
        let components: Vec<&str> = path
            .components()
            .filter_map(|c| c.as_os_str().to_str())
            .collect();
        let full: String = path.to_string_lossy().into_owned();
        for pat in &self.patterns {
            let pat = pat.as_str();
            if pat.starts_with('*') {
                // Suffix match, e.g. `*.log` → ignore `foo.log`.
                let suffix = pat.strip_prefix('*').unwrap_or(pat);
                if full.ends_with(suffix) {
                    return true;
                }
                continue;
            }
            // Component match: any path segment equal to the pattern, or the
            // pattern appearing as a directory segment (`/pat/` or trailing).
            if components.contains(&pat) {
                return true;
            }
            if full == pat
                || full.contains(&format!("/{pat}/"))
                || full.ends_with(&format!("/{pat}"))
            {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn component_match_ignores_file_and_dir() {
        let f = IgnoreFilter::load(std::path::Path::new("nonexistent"))
            .with_pattern("node_modules".to_string());
        assert!(f.is_ignored(&p("a/node_modules")));
        assert!(f.is_ignored(&p("node_modules")));
        assert!(!f.is_ignored(&p("a/node_modules.txt")));
    }

    #[test]
    fn suffix_match() {
        let f = IgnoreFilter::new().with_pattern("*.log".to_string());
        assert!(f.is_ignored(&p("app.log")));
        assert!(f.is_ignored(&p("dir/debug.log")));
        assert!(!f.is_ignored(&p("dir/login.txt")));
    }

    #[test]
    fn comment_and_blank_lines_ignored() {
        let contents = "# a comment\n\nnode_modules\n";
        std::fs::write("/tmp/meow_ignore_test", contents).ok();
        let f = IgnoreFilter::load(std::path::Path::new("/tmp/meow_ignore_test"));
        assert!(f.is_ignored(&p("node_modules")));
        assert!(!f.is_ignored(&p("src/main.rs")));
    }
}

// Test-only helper to inject a pattern.
impl IgnoreFilter {
    #[cfg(test)]
    fn with_pattern(mut self, pat: String) -> Self {
        self.patterns.push(pat);
        self
    }
}
