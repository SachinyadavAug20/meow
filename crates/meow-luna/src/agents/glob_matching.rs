//! Simple glob matcher for domain-scope path patterns.
//!
//! `**` matches anything (including `/`), `*` matches anything except `/`,
//! `?` matches a single character except `/`. Case-sensitive.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

/// Match `glob` against string `s`. Supports `**`, `*`, and `?` wildcards.
pub(crate) fn match_glob_str(glob: &str, s: &str) -> bool {
    if glob.is_empty() {
        return s.is_empty();
    }
    // Handle `**`: matches zero or more characters (including `/`).
    if let Some(rest) = glob.strip_prefix("**") {
        if rest.is_empty() {
            return true; // `**` at end matches everything remaining
        }
        // Iterate only valid UTF-8 char boundaries so multi-byte strings
        // (e.g. "café.rs", "→arrow.rs") never panic on byte-slice.
        let boundaries = s
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(s.len()));
        for k in boundaries {
            if match_glob_str(rest, &s[k..]) {
                return true;
            }
        }
        return false;
    }
    // Handle `*`: matches zero or more characters except `/`.
    if let Some(rest) = glob.strip_prefix('*') {
        let boundaries = s
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(s.len()));
        for k in boundaries {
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
    // Literal character match. Uses `chars()` so multi-byte UTF-8 in either
    // string never causes a byte/char-index panic (see V5.3 fix).
    let mut g_chars = glob.chars();
    let g_first = g_chars.next();
    let g_rest = g_chars.as_str();
    let s_first = s.chars().next();
    let s_rest = s_first.map_or("", |c| &s[c.len_utf8()..]);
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
    fn glob_matches_star_star() {
        assert!(match_glob_str(
            "crates/meow-luna/**",
            "crates/meow-luna/src/skills/schema.rs"
        ));
        assert!(!match_glob_str(
            "crates/meow-luna/**",
            "crates/meow-ui/src/view.rs"
        ));
    }

    #[test]
    fn glob_matches_single_star() {
        assert!(match_glob_str(
            "crates/*/tests/*.rs",
            "crates/meow-luna/tests/x.rs"
        ));
        assert!(!match_glob_str(
            "crates/*/tests/*.rs",
            "crates/meow-luna/src/x.rs"
        ));
    }

    #[test]
    fn glob_matches_multi_byte_utf8() {
        // Multi-byte characters in strings must not cause panics.
        assert!(match_glob_str("*.rs", "café.rs"));
        assert!(match_glob_str("*.rs", "→arrow.rs"));
        assert!(match_glob_str("*.rs", "₹pee.rs"));
        assert!(match_glob_str("café*", "caféLatte"));
        assert!(!match_glob_str("café*", "coffee.rs"));
        assert!(match_glob_str("?", "é"));
        assert!(!match_glob_str("?", "/"));
        assert!(!match_glob_str("ab", "a🅱"));
    }
}
