//! Automatic Secret Redaction Guard for Luna.
//!
//! Pure-Rust zero-regex-bloat scanner that redacts leaked API keys and tokens
//! to `[REDACTED_SECRET]` before tool outputs leave the machine to a remote
//! LLM or get saved to `.meow/sessions/*.json`. Zero new crate dependencies.
//!
//! Individual pattern layers live in [`crate::redaction_patterns`].

use crate::redaction_patterns::{
    redact_bearer_tokens, redact_env_assignments, redact_jwt_tokens, redact_pem_blocks,
    redact_prefix_based,
};

/// Scan `input` for high-confidence secret tokens and replace each with
/// `[REDACTED_SECRET]`.
///
/// Applies multiple layers: prefix-based tokens, `Authorization: Bearer`,
/// `.env` assignments, JWTs (`eyJ...`), and PEM private key blocks.
///
/// Returns `(sanitized_text, redaction_count)`.
pub fn redact_secrets(input: &str) -> (String, usize) {
    let (text, c1) = redact_prefix_based(input);
    let (text, c2) = redact_bearer_tokens(&text);
    let (text, c3) = redact_env_assignments(&text);
    let (text, c4) = redact_jwt_tokens(&text);
    let (text, c5) = redact_pem_blocks(&text);
    (text, c1 + c2 + c3 + c4 + c5)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn redacts_bearer_token() {
        let (out, count) =
            redact_secrets("Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9");
        assert_eq!(count, 1);
        assert!(!out.contains("eyJhbGci"));
        assert!(out.contains("Authorization: Bearer [REDACTED_SECRET]"));
    }

    #[test]
    fn redacts_env_assignments() {
        let (out, count) = redact_secrets("API_KEY=sk-1234567890abcdefghij SECRET=mysecret");
        // 3 redactions: prefix scan catches `sk-...`, env scan catches `API_KEY=...` and `SECRET=...`
        assert_eq!(count, 3);
        assert!(!out.contains("sk-1234567890"));
        assert!(!out.contains("mysecret"));
        assert!(out.contains("API_KEY=[REDACTED_SECRET]"));
        assert!(out.contains("SECRET=[REDACTED_SECRET]"));
    }

    #[test]
    fn redacts_jwt() {
        let (out, count) = redact_secrets(
            "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNtP",
        );
        assert_eq!(count, 1);
        assert!(!out.contains("eyJhbGci"));
        assert!(out.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn redacts_pem_private_key() {
        let pem = "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC...\n-----END PRIVATE KEY-----";
        let (out, count) = redact_secrets(pem);
        assert_eq!(count, 1);
        assert!(!out.contains("MIIEvQIBADAN"));
        assert!(!out.contains("-----BEGIN PRIVATE KEY-----"));
        assert!(!out.contains("-----END PRIVATE KEY-----"));
        assert!(out.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn redacts_pem_rsa_private_key() {
        let pem =
            "-----BEGIN RSA PRIVATE KEY-----\nMIIEpAIBAAKCAQEA...\n-----END RSA PRIVATE KEY-----";
        let (out, count) = redact_secrets(pem);
        assert_eq!(count, 1);
        assert!(!out.contains("MIIEpAIBAAKCAQEA"));
        assert!(out.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn redact_combines_all_layers() {
        let text = "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9 API_KEY=sk-1234567890abcdefghij -----BEGIN PRIVATE KEY-----\nMIIEvQIBADAN...\n-----END PRIVATE KEY-----";
        let (_out, count) = redact_secrets(text);
        // 4 redactions: bearer token (1) + sk-... prefix (1) + API_KEY env (1) + PEM block (1)
        assert_eq!(count, 4);
    }
}
