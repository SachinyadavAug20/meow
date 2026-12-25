//! Simple glob matching used by the skill registry.
//!
//! `**` matches anything (including `/`), `*` matches anything except `/`,
//! `?` matches a single char except `/`.

/// Return `true` if `glob` matches `path`.
pub fn glob_matches(glob: &str, path: &std::path::Path) -> bool {
    let s = path.to_string_lossy();
    glob_match_str(glob, &s)
}

fn glob_match_str(glob: &str, s: &str) -> bool {
    if glob.is_empty() {
        return s.is_empty();
    }
    if glob == "**" {
        return true;
    }
    if let Some(rest) = glob.strip_prefix("**") {
        if rest.is_empty() {
            return true;
        }
        // Iterate only valid UTF-8 char boundaries so multi-byte strings
        // (e.g. "café.rs", "→arrow.rs") never panic on byte-slice.
        let boundaries = s
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(s.len()));
        for k in boundaries {
            if glob_match_str(rest, &s[k..]) {
                return true;
            }
        }
        return false;
    }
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
            if glob_match_str(rest, &s[k..]) {
                return true;
            }
        }
        return false;
    }
    if let Some(rest) = glob.strip_prefix('?') {
        let mut chars = s.chars();
        match chars.next() {
            Some(c) if c != '/' => return glob_match_str(rest, chars.as_str()),
            _ => return false,
        }
    }
    // Literal character match.
    let mut g_chars = glob.chars();
    let g_first = g_chars.next();
    let g_rest = g_chars.as_str();
    let s_first = s.chars().next();
    let s_rest = s_first.map_or("", |c| &s[c.len_utf8()..]);
    if g_first == s_first {
        glob_match_str(g_rest, s_rest)
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob_matches_star_star() {
        assert!(glob_match_str(
            "crates/meow-luna/**",
            "crates/meow-luna/src/skills/schema.rs"
        ));
        assert!(!glob_match_str(
            "crates/meow-luna/**",
            "crates/meow-ui/src/view.rs"
        ));
    }

    #[test]
    fn glob_matches_single_star() {
        assert!(glob_match_str(
            "crates/*/tests/*.rs",
            "crates/meow-luna/tests/x.rs"
        ));
        assert!(!glob_match_str(
            "crates/*/tests/*.rs",
            "crates/meow-luna/src/x.rs"
        ));
    }

    #[test]
    fn glob_matches_multi_byte_utf8() {
        // Multi-byte characters in strings must not cause split_at() panics.
        assert!(glob_match_str("*.rs", "café.rs"));
        assert!(glob_match_str("*.rs", "→arrow.rs"));
        assert!(glob_match_str("*.rs", "₹pee.rs"));
        assert!(glob_match_str("café*", "caféLatte"));
        assert!(!glob_match_str("café*", "coffee.rs"));
        assert!(glob_match_str("?", "é"));
        assert!(!glob_match_str("?", "/"));
        assert!(!glob_match_str("ab", "a🅱"));
    }
}
