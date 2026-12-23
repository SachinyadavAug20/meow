//! Automatic Secret Redaction Guard for Luna.
//!
//! Pure-Rust zero-regex-bloat scanner that redacts leaked API keys and tokens
//! to `[REDACTED_SECRET]` before tool outputs leave the machine to a remote
//! LLM or get saved to `.meow/sessions/*.json`. Zero new crate dependencies.

/// Secret token prefixes to scan for, with the minimum token length required
/// after the prefix to avoid false positives on short words.
const SECRET_PREFIXES: &[(&str, usize)] = &[
    ("nvapi-", 12),      // NVIDIA NIM API keys
    ("sk-ant-", 12),     // Anthropic API keys
    ("sk-", 20),         // OpenAI / Stripe-style keys (>= 20 to avoid false positives)
    ("AIza", 24),        // Google / Gemini API keys
    ("ghp_", 12),        // GitHub personal access tokens
    ("github_pat_", 12), // GitHub fine-grained PATs
    ("gho_", 12),        // GitHub OAuth tokens
    ("AKIA", 16),        // AWS Access Key IDs (>= 16 uppercase alnum)
    ("xoxb-", 12),       // Slack bot tokens
    ("xoxp-", 12),       // Slack user tokens
];

/// Redaction placeholder.
const REDACTED: &str = "[REDACTED_SECRET]";

/// Scan `input` for high-confidence secret tokens and replace each with
/// `[REDACTED_SECRET]`.
///
/// Returns `(sanitized_text, redaction_count)`.
pub fn redact_secrets(input: &str) -> (String, usize) {
    let mut out = String::with_capacity(input.len());
    let mut count = 0usize;
    let mut remaining = input;
    while !remaining.is_empty() {
        // Find the earliest secret prefix in the remaining text.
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
            // No more secrets; push the rest and finish.
            out.push_str(remaining);
            break;
        };
        // Push everything before the match.
        out.push_str(&remaining[..idx]);
        // Advance past the prefix.
        let after_prefix = &remaining[idx + prefix.len()..];
        // Count consecutive token chars: [A-Za-z0-9_\-.]
        let token_len = after_prefix
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == '.')
            .count();
        if token_len >= min_len {
            // Confirmed secret: redact the prefix + token.
            out.push_str(REDACTED);
            count += 1;
            remaining = &after_prefix[token_len..];
        } else {
            // Not a valid secret (token too short); push the prefix and continue.
            out.push_str(prefix);
            remaining = after_prefix;
        }
    }
    (out, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_nvapi_key() {
        let (out, count) = redact_secrets("key: nvapi-xyz123abcdefghij");
        assert_eq!(count, 1);
        assert!(!out.contains("nvapi-"));
        assert!(out.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn redacts_anthropic_key() {
        let (out, count) = redact_secrets("sk-ant-1234567890abcdef");
        assert_eq!(count, 1);
        assert!(!out.contains("sk-ant-"));
    }

    #[test]
    fn redacts_openai_key() {
        let (out, count) = redact_secrets("sk-1234567890abcdefghijkl");
        assert_eq!(count, 1);
        assert!(!out.contains("sk-"));
    }

    #[test]
    fn sk_short_key_not_redacted_false_positive() {
        // "sk-" with a short token (< 20 chars) should NOT be redacted.
        let (out, count) = redact_secrets("sk-abc123");
        assert_eq!(count, 0);
        assert_eq!(out, "sk-abc123");
    }

    #[test]
    fn redacts_google_key() {
        let (out, count) = redact_secrets("AIza1234567890abcdefghijklmn");
        assert_eq!(count, 1);
        assert!(!out.contains("AIza"));
    }

    #[test]
    fn redacts_github_token() {
        let (out, count) = redact_secrets("ghp_1234567890ab");
        assert_eq!(count, 1);
        assert!(!out.contains("ghp_"));
    }

    #[test]
    fn redacts_github_pat() {
        let (out, count) = redact_secrets("github_pat_1234567890abcd");
        assert_eq!(count, 1);
        assert!(!out.contains("github_pat_"));
    }

    #[test]
    fn redacts_aws_key() {
        let (out, count) = redact_secrets("AKIAIOSFODNN7EXAMPLE");
        assert_eq!(count, 1);
        assert!(!out.contains("AKIA"));
    }

    #[test]
    fn redacts_slack_tokens() {
        let (out, count) = redact_secrets("xoxb-1234567890ab and xoxp-1234567890ab");
        assert_eq!(count, 2);
        assert!(!out.contains("xoxb-"));
        assert!(!out.contains("xoxp-"));
    }

    #[test]
    fn redacts_multiple_secrets() {
        let (_out, count) = redact_secrets("nvapi-abc123def456ghi sk-ant-xyz789uvw012rst");
        assert_eq!(count, 2);
    }

    #[test]
    fn preserves_normal_code_identifiers() {
        let code = "let sk = 42; let nvapi = 'hello'; let AKIA = true;";
        let (out, count) = redact_secrets(code);
        assert_eq!(count, 0);
        assert_eq!(out, code);
    }

    #[test]
    fn empty_input() {
        let (out, count) = redact_secrets("");
        assert_eq!(count, 0);
        assert_eq!(out, "");
    }

    #[test]
    fn no_secrets() {
        let text = "print('hello world')\nfn main() {}\n";
        let (out, count) = redact_secrets(text);
        assert_eq!(count, 0);
        assert_eq!(out, text);
    }

    #[test]
    fn secret_at_end_of_string() {
        let (out, count) = redact_secrets("token=sk-1234567890abcdefghijkl");
        assert_eq!(count, 1);
        assert_eq!(out, "token=[REDACTED_SECRET]");
    }

    #[test]
    fn token_chars_include_dash_and_dot() {
        let (out, count) = redact_secrets("sk-abc.def-ghi_jkl123456789");
        assert_eq!(count, 1);
        assert!(!out.contains("sk-"));
    }
}
