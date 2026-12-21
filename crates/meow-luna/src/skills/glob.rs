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
        for k in 0..=s.len() {
            if glob_match_str(rest, &s[k..]) {
                return true;
            }
        }
        return false;
    }
    if let Some(rest) = glob.strip_prefix('*') {
        for k in 0..=s.len() {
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
        if let Some((_first, rest_s)) = s.split_once(|c: char| c != '/') {
            let _ = rest_s;
            return glob_match_str(rest, &s[1..]);
        }
        return false;
    }
    let (g_first, g_rest) = glob.split_at(1);
    if g_first.is_empty() {
        return glob_match_str(g_rest, s);
    }
    let (s_first, s_rest) = s.split_at(1.min(s.len()));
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
}
