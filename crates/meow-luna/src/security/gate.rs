//! Unified outbound AI security gate.
//!
//! Every outbound AI request (Chat, `Ctrl+K`, Commit Message draft, Branch
//! Review diff, and FIM ghost completions) must pass through
//! [`SecurityGate::prepare_outbound`] before reaching the network. It is the
//! single chokepoint that enforces, in strict deterministic order:
//!
//!   1. `Policy` check — `disable_ai`, then `allowed_providers`
//!   2. Local-Only loopback URL validation (when `force_local_only` or the
//!      user's `local_only` toggle is active)
//!   3. `ContextShield` file-path check — sensitive paths (`.env*`, `*.pem`,
//!      `id_rsa`, `credentials.json`, `*secret*`, `.meowignore`) are blocked
//!   4. `redact_secrets` scrubbing of all outbound prompt/context text
//!
//! Returning a structured verdict makes it structurally impossible for any AI
//! feature to bypass DLP: there is one place to audit, one set of unit tests,
//! and no duplicated policy/redaction logic scattered across callers.

use crate::redaction::redact_secrets;
use crate::security::ContextShield;
use crate::security::policy::Policy;
use crate::url_validation::validate_loopback_url;
use std::path::Path;

/// The result of a successful gate pass: the sanitized text safe to send
/// outbound, plus the number of secrets redacted (for footer badges and
/// `ai_usage.jsonl`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboundVerdict {
    /// `text` with secrets replaced by `[REDACTED_SECRET]`.
    pub sanitized_text: String,
    /// How many secrets were redacted (surface in a footer badge / ledger).
    pub redacted_count: usize,
}

/// Error returned when a request is rejected by the gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateError {
    /// Outbound AI is disabled by corporate policy (`disable_ai`).
    AiDisabled,
    /// The provider kind label is not on the policy allowlist.
    ProviderBlocked { provider: String },
    /// Local-Only Mode is active and the base URL is not loopback.
    NotLocalOnly { url: String },
    /// The context path matches a sensitive/ignore pattern.
    ContextShielded { name: String },
}

impl std::fmt::Display for GateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GateError::AiDisabled => write!(
                f,
                "Outbound AI is disabled by corporate policy (policy.toml). \
                 Contact your IT administrator to re-enable."
            ),
            GateError::ProviderBlocked { provider } => write!(
                f,
                "Provider '{provider}' is blocked by corporate policy (policy.toml)."
            ),
            GateError::NotLocalOnly { url } => write!(f, "{url}"),
            GateError::ContextShielded { name } => {
                write!(f, "Blocked by corporate context policy: '{name}'")
            }
        }
    }
}

/// The enterprise security gate for outbound AI requests.
#[derive(Debug, Clone, Default)]
pub struct SecurityGate;

impl SecurityGate {
    /// Run `text` (the outbound prompt/context for a single AI turn) through
    /// the full security pipeline and return a sanitized verdict, or the first
    /// failing guardrail.
    ///
    /// # Order (deterministic)
    ///
    /// 1. `disable_ai` — refuse outright.
    /// 2. `allowed_providers` — refuse providers not on the allowlist.
    /// 3. Local-Only — refuse non-loopback base URLs when loopback-only is in
    ///    effect.
    /// 4. `ContextShield` — refuse when `context_path` matches a sensitive
    ///    pattern (skipped when `None`).
    /// 5. `redact_secrets` — scrub all remaining secret tokens from `text`.
    ///
    /// `local_only` is the already-resolved effective local-only setting
    /// (`policy.force_local_only || user_local_only`).
    pub fn prepare_outbound(
        policy: &Policy,
        local_only: bool,
        provider_label: &str,
        base_url: &str,
        root: &Path,
        context_path: Option<&Path>,
        text: &str,
    ) -> Result<OutboundVerdict, GateError> {
        // 1. Policy: `disable_ai` — refuse outright before anything else.
        if policy.disable_ai {
            return Err(GateError::AiDisabled);
        }

        // 1. Policy: `allowed_providers` — block providers not on the allowlist.
        if !policy.provider_allowed(provider_label) {
            return Err(GateError::ProviderBlocked {
                provider: provider_label.to_string(),
            });
        }

        // 2. Local-Only loopback URL validation (before any network call).
        if local_only {
            validate_loopback_url(base_url).map_err(|msg| GateError::NotLocalOnly { url: msg })?;
        }

        // 3. `ContextShield` file-path check (only when a path is given).
        if let Some(path) = context_path {
            let shield = ContextShield::load(root);
            if let Some(blocked) = shield.is_blocked(path) {
                return Err(GateError::ContextShielded { name: blocked.name });
            }
        }

        // 4. `redact_secrets` scrubbing of all outbound prompt/context text.
        let (sanitized, redacted_count) = redact_secrets(text);

        Ok(OutboundVerdict {
            sanitized_text: sanitized,
            redacted_count,
        })
    }

    /// Convenience: prepare text for an outbound turn with no file-path
    /// context (the Chat / `Ctrl+K` path).
    pub fn prepare_text(
        policy: &Policy,
        local_only: bool,
        provider_label: &str,
        base_url: &str,
        root: &Path,
        text: &str,
    ) -> Result<OutboundVerdict, GateError> {
        Self::prepare_outbound(
            policy,
            local_only,
            provider_label,
            base_url,
            root,
            None,
            text,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        env::temp_dir().join(format!("meow-gate-test-{name}-{}", std::process::id()))
    }

    #[test]
    fn disabled_ai_refuses_before_anything_else() {
        let dir = temp_dir("disabled");
        fs::create_dir_all(&dir).unwrap();
        let policy = Policy {
            disable_ai: true,
            ..Default::default()
        };
        let err = SecurityGate::prepare_text(
            &policy,
            false,
            "Ollama",
            "http://localhost:11434",
            &dir,
            "hello",
        )
        .unwrap_err();
        assert!(matches!(err, GateError::AiDisabled));
    }

    #[test]
    fn disallowed_provider_is_blocked() {
        let dir = temp_dir("provider");
        fs::create_dir_all(&dir).unwrap();
        let policy = Policy {
            allowed_providers: Some(vec!["Ollama".to_string()]),
            ..Default::default()
        };
        let err = SecurityGate::prepare_text(
            &policy,
            false,
            "Anthropic",
            "http://localhost:11434",
            &dir,
            "hello",
        )
        .unwrap_err();
        assert!(matches!(err, GateError::ProviderBlocked { provider } if provider == "Anthropic"));
    }

    #[test]
    fn non_loopback_blocked_when_local_only() {
        let dir = temp_dir("local");
        fs::create_dir_all(&dir).unwrap();
        let policy = Policy::default();
        let err = SecurityGate::prepare_text(
            &policy,
            true,
            "OpenAI Compatible",
            "https://api.openai.com/v1",
            &dir,
            "hello",
        )
        .unwrap_err();
        assert!(matches!(err, GateError::NotLocalOnly { .. }));
    }

    #[test]
    fn sensitive_context_path_blocked() {
        let dir = temp_dir("shield");
        fs::create_dir_all(&dir).unwrap();
        let policy = Policy::default();
        let err = SecurityGate::prepare_outbound(
            &policy,
            false,
            "Ollama",
            "http://localhost:11434",
            &dir,
            Some(std::path::Path::new(".env")),
            "hello",
        )
        .unwrap_err();
        assert!(matches!(err, GateError::ContextShielded { .. }));
    }

    #[test]
    fn redact_secrets_scrubbed_and_count_returned() {
        let dir = temp_dir("redact");
        fs::create_dir_all(&dir).unwrap();
        let policy = Policy::default();
        let verdict = SecurityGate::prepare_text(
            &policy,
            false,
            "Ollama",
            "http://localhost:11434",
            &dir,
            "key: sk-ant-1234567890abcdef",
        )
        .unwrap();
        assert!(!verdict.sanitized_text.contains("sk-ant-"));
        assert!(verdict.sanitized_text.contains("[REDACTED_SECRET]"));
        assert_eq!(verdict.redacted_count, 1);
    }

    #[test]
    fn clean_text_passes_unmodified_except_count_zero() {
        let dir = temp_dir("clean");
        fs::create_dir_all(&dir).unwrap();
        let policy = Policy::default();
        let verdict = SecurityGate::prepare_text(
            &policy,
            false,
            "Ollama",
            "http://localhost:11434",
            &dir,
            "print('hello world')",
        )
        .unwrap();
        assert_eq!(verdict.sanitized_text, "print('hello world')");
        assert_eq!(verdict.redacted_count, 0);
    }

    #[test]
    fn loopback_url_allowed_when_local_only() {
        let dir = temp_dir("loopback-ok");
        fs::create_dir_all(&dir).unwrap();
        let policy = Policy::default();
        let verdict = SecurityGate::prepare_text(
            &policy,
            true,
            "Ollama",
            "http://127.0.0.1:11434",
            &dir,
            "hello",
        )
        .unwrap();
        assert_eq!(verdict.sanitized_text, "hello");
    }
}
