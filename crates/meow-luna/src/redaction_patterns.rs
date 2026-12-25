//! Individual redaction pattern layers for [`crate::redaction::redact_secrets`].
//! Extracted so `redaction.rs` stays under the 300 LOC cap.

/// `.env`-style assignment keys whose values are redacted.
pub(crate) const ENV_KEYS: &[&str] = &["API_KEY", "SECRET", "PASSWORD", "TOKEN"];

/// Redaction placeholder.
pub(crate) const REDACTED: &str = "[REDACTED_SECRET]";

/// Original prefix-based secret scanner (API keys, tokens, etc.).
pub(crate) fn redact_prefix_based(input: &str) -> (String, usize) {
    const SECRET_PREFIXES: &[(&str, usize)] = &[
        ("nvapi-", 12),
        ("sk-ant-", 12),
        ("sk-", 20),
        ("AIza", 24),
        ("ghp_", 12),
        ("github_pat_", 12),
        ("gho_", 12),
        ("AKIA", 16),
        ("xoxb-", 12),
        ("xoxp-", 12),
    ];
    let mut out = String::with_capacity(input.len());
    let mut count = 0usize;
    let mut remaining = input;
    while !remaining.is_empty() {
        let mut best: Option<(&str, usize, usize)> = None;
        for (prefix, min_len) in SECRET_PREFIXES {
            if let Some(idx) = remaining.find(prefix) {
                match best {
                    None => best = Some((prefix, *min_len, idx)),
                    Some((_, _, best_idx)) if idx < best_idx => {
                        best = Some((prefix, *min_len, idx));
                    }
                    _ => {}
                }
            }
        }
        let Some((prefix, min_len, idx)) = best else {
            out.push_str(remaining);
            break;
        };
        out.push_str(&remaining[..idx]);
        let after_prefix = &remaining[idx + prefix.len()..];
        let token_len = after_prefix
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == '.')
            .count();
        if token_len >= min_len {
            out.push_str(REDACTED);
            count += 1;
            remaining = &after_prefix[token_len..];
        } else {
            out.push_str(prefix);
            remaining = after_prefix;
        }
    }
    (out, count)
}

/// Redact `Authorization: Bearer <token>` headers.
pub(crate) fn redact_bearer_tokens(input: &str) -> (String, usize) {
    const PREFIX: &str = "Authorization: Bearer ";
    let mut out = String::with_capacity(input.len());
    let mut count = 0usize;
    let mut remaining = input;
    while let Some(idx) = remaining.find(PREFIX) {
        out.push_str(&remaining[..idx]);
        out.push_str(PREFIX);
        let after = &remaining[idx + PREFIX.len()..];
        let token_len = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_')
            .count();
        if token_len >= 8 {
            out.push_str(REDACTED);
            count += 1;
            remaining = &after[token_len..];
        } else {
            remaining = after;
        }
    }
    out.push_str(remaining);
    (out, count)
}

/// Redact `.env`-style assignments: `API_KEY=`, `SECRET=`, `PASSWORD=`, `TOKEN=`.
pub(crate) fn redact_env_assignments(input: &str) -> (String, usize) {
    let mut out = String::with_capacity(input.len());
    let mut count = 0usize;
    let mut remaining = input;
    loop {
        let mut best: Option<(usize, &str)> = None;
        for key in ENV_KEYS {
            let pattern = format!("{key}=");
            if let Some(idx) = remaining.find(&pattern) {
                match best {
                    None => best = Some((idx, key)),
                    Some((best_idx, _)) if idx < best_idx => best = Some((idx, key)),
                    _ => {}
                }
            }
        }
        let Some((idx, key)) = best else {
            break;
        };
        out.push_str(&remaining[..idx]);
        out.push_str(key);
        out.push('=');
        let after = &remaining[idx + key.len() + 1..];
        let val_len = after.chars().take_while(|c| !c.is_whitespace()).count();
        if val_len >= 1 {
            out.push_str(REDACTED);
            count += 1;
            remaining = &after[val_len..];
        } else {
            remaining = after;
        }
    }
    out.push_str(remaining);
    (out, count)
}

/// Redact JWT tokens starting with `eyJ`.
pub(crate) fn redact_jwt_tokens(input: &str) -> (String, usize) {
    const PREFIX: &str = "eyJ";
    let mut out = String::with_capacity(input.len());
    let mut count = 0usize;
    let mut remaining = input;
    while let Some(idx) = remaining.find(PREFIX) {
        if idx > 0 {
            // `find()` returns a byte index; use char-based slicing so the
            // preceding character is read correctly even with multi-byte UTF-8
            // before the prefix (prevents a chars().nth() panic).
            let prev = remaining[..idx].chars().last().unwrap_or('\0');
            if prev.is_ascii_alphanumeric() || prev == '_' || prev == '-' || prev == '.' {
                out.push_str(&remaining[..=idx]);
                remaining = &remaining[idx + 1..];
                continue;
            }
        }
        out.push_str(&remaining[..idx]);
        let after = &remaining[idx + PREFIX.len()..];
        let token_len = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_')
            .count();
        if token_len >= 20 {
            out.push_str(REDACTED);
            count += 1;
            remaining = &after[token_len..];
        } else {
            out.push_str(PREFIX);
            remaining = after;
        }
    }
    out.push_str(remaining);
    (out, count)
}

/// Redact PEM private key blocks (`-----BEGIN ... PRIVATE KEY-----` ... `-----END ...`).
pub(crate) fn redact_pem_blocks(input: &str) -> (String, usize) {
    const BEGIN: &str = "-----BEGIN ";
    const PRIVATE_KEY_SUFFIX: &str = " PRIVATE KEY-----";
    let mut out = String::with_capacity(input.len());
    let mut count = 0usize;
    let mut remaining = input;
    while let Some(begin_idx) = remaining.find(BEGIN) {
        let after_begin = &remaining[begin_idx + BEGIN.len()..];
        let Some(pk_idx) = after_begin.find(PRIVATE_KEY_SUFFIX) else {
            out.push_str(&remaining[..=begin_idx]);
            remaining = &remaining[begin_idx + 1..];
            continue;
        };
        let key_type = &after_begin[..pk_idx];
        out.push_str(&remaining[..begin_idx]);
        let end_marker = format!("-----END {key_type} PRIVATE KEY-----");
        let rest = &after_begin[pk_idx + PRIVATE_KEY_SUFFIX.len()..];
        if let Some(end_idx) = rest.find(&end_marker) {
            out.push_str(REDACTED);
            count += 1;
            remaining = &rest[end_idx + end_marker.len()..];
        } else {
            out.push_str(REDACTED);
            count += 1;
            remaining = "";
        }
    }
    out.push_str(remaining);
    (out, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_jwt_multi_byte_prefix_does_not_panic() {
        // Multi-byte UTF-8 before `eyJ` must not cause chars().nth() to panic
        // (find() returns a byte index, not a char index).
        let input = "é→₹ eyJabc123def456ghi789jkl012";
        let (out, count) = redact_jwt_tokens(input);
        assert_eq!(count, 1);
        assert!(!out.contains("eyJabc123def456ghi789jkl012"));
        assert!(out.contains("é→₹ "));
        assert!(out.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn redact_jwt_token_is_redacted() {
        let input = "token eyJabc123def456ghi789jkl012 end";
        let (out, count) = redact_jwt_tokens(input);
        assert_eq!(count, 1);
        assert!(!out.contains("eyJabc123def456ghi789jkl012"));
        assert!(out.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn redact_jwt_short_token_not_redacted() {
        let input = "token eyJshort end";
        let (out, count) = redact_jwt_tokens(input);
        assert_eq!(count, 0);
        assert_eq!(out, input);
    }

    #[test]
    fn redact_jwt_adjacent_to_word_char_not_redacted() {
        let input = "xeyJabc123def456ghi789jkl012";
        let (out, count) = redact_jwt_tokens(input);
        assert_eq!(count, 0);
        assert_eq!(out, input);
    }
}
