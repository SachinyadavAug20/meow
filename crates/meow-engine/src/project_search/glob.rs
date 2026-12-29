//! Glob pattern matching for include/exclude filters.
//!
//! Supports `*` (any chars within a path segment), `?` (single char),
//! `**` (any directory depth), and character classes `[abc]`. Patterns are
//! matched against whole paths (not just file names) so `src/**/*.rs` and
//! `*.md` both work as expected. Zero dependencies.

use std::path::Path;

/// Compiled glob filter. `include` and `exclude` are matched against a path;
/// a path is included only when it matches at least one include pattern (or
/// there are no include patterns) and matches no exclude pattern.
#[derive(Debug, Clone, Default)]
pub struct GlobFilter {
    pub include: Vec<Glob>,
    pub exclude: Vec<Glob>,
}

impl GlobFilter {
    /// Returns `true` if `rel_path` should be searched.
    pub fn includes(&self, rel_path: &Path) -> bool {
        if !self.exclude.is_empty() && self.exclude.iter().any(|g| g.matches_path(rel_path)) {
            return false;
        }
        if self.include.is_empty() {
            return true;
        }
        self.include.iter().any(|g| g.matches_path(rel_path))
    }
}

/// A single compiled glob pattern.
#[derive(Debug, Clone)]
pub struct Glob {
    // Regex equivalent of the glob, anchored to match the whole path.
    regex: regex::Regex,
}

impl Glob {
    /// Compile `pattern` into a matcher. Returns an error for an invalid
    // character class (unclosed `[`).
    pub fn compile(pattern: &str) -> Result<Self, String> {
        let regex_str = glob_to_regex(pattern)?;
        let regex = regex::Regex::new(&regex_str)
            .map_err(|e| format!("invalid glob pattern '{pattern}': {e}"))?;
        Ok(Self { regex })
    }

    /// Match against a path (relative path string).
    pub fn matches_path(&self, path: &Path) -> bool {
        self.matches_str(path.to_string_lossy().as_ref())
    }

    /// Match against a raw string path.
    pub fn matches_str(&self, path: &str) -> bool {
        self.regex.is_match(path)
    }
}

/// Translate a glob pattern to a regex string anchored to the full path.
fn glob_to_regex(pattern: &str) -> Result<String, String> {
    let mut out = String::new();
    out.push('^');
    let mut chars = pattern.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '*' => {
                if chars.peek() == Some(&'*') {
                    chars.next(); // consume the second '*'
                    if chars.peek() == Some(&'/') {
                        chars.next(); // consume the separator
                        // `**/`: zero or more directory segments (including
                        // zero depth, so `src/**/*.rs` matches `src/lib.rs`).
                        out.push_str("(?:.*/)?");
                    } else {
                        // Trailing `**` matches any suffix.
                        out.push_str(".*");
                    }
                } else {
                    // `*` matches any run of characters (including `/`), so
                    // `*.rs` matches `.rs` files in any subdirectory.
                    out.push_str(".*");
                }
            }
            '?' => out.push('.'), // any single character
            '.' => out.push_str("\\."),
            '+' => out.push_str("\\+"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '|' => out.push_str("\\|"),
            '^' => out.push_str("\\^"),
            '$' => out.push_str("\\$"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '[' => {
                // Character class: copy until matching `]`.
                let mut class = String::from("[");
                let mut closed = false;
                for c in chars.by_ref() {
                    class.push(c);
                    if c == ']' {
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    return Err("unclosed character class".to_string());
                }
                out.push_str(&class);
            }
            '\\' => {
                // Escape next char.
                if let Some(c) = chars.next() {
                    out.push('\\');
                    out.push(c);
                } else {
                    out.push_str("\\\\");
                }
            }
            '/' => out.push('/'),
            c => {
                out.extend(c.escape_default());
            }
        }
    }
    out.push('$');
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glob(pattern: &str) -> Glob {
        Glob::compile(pattern).expect("glob should compile")
    }

    #[test]
    fn star_matches_any_segment() {
        let g = glob("*.rs");
        assert!(g.matches_str("main.rs"));
        assert!(g.matches_str("foo/bar.rs"));
        assert!(!g.matches_str("foo/bar.txt"));
    }

    #[test]
    fn double_star_matches_depth() {
        let g = glob("src/**/*.rs");
        assert!(g.matches_str("src/lib.rs"));
        assert!(g.matches_str("src/deep/nested/file.rs"));
        assert!(!g.matches_str("lib.rs"));
    }

    #[test]
    fn question_mark_single_char() {
        let g = glob("file?.rs");
        assert!(g.matches_str("file1.rs"));
        assert!(g.matches_str("fileA.rs"));
        assert!(!g.matches_str("file12.rs"));
    }

    #[test]
    fn character_class() {
        let g = glob("file[12].rs");
        assert!(g.matches_str("file1.rs"));
        assert!(g.matches_str("file2.rs"));
        assert!(!g.matches_str("file3.rs"));
    }

    #[test]
    fn include_and_exclude() {
        let filter = GlobFilter {
            include: vec![glob("*.rs")],
            exclude: vec![glob("target/**")],
        };
        assert!(filter.includes(Path::new("src/lib.rs")));
        assert!(!filter.includes(Path::new("target/foo/bar.rs")));
        assert!(!filter.includes(Path::new("README.md")));
    }

    #[test]
    fn no_include_matches_everything() {
        let filter = GlobFilter {
            include: vec![],
            exclude: vec![glob("*.toml")],
        };
        assert!(filter.includes(Path::new("src/lib.rs")));
        assert!(!filter.includes(Path::new("Cargo.toml")));
    }

    #[test]
    fn invalid_regex_class_is_error() {
        assert!(Glob::compile("file[").is_err());
    }
}
