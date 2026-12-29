//! Enterprise policy guardrail for Luna.
//!
//! Reads an optional, read-only `~/.config/meow/policy.toml` (never
//! auto-created) and applies corporate guardrails on top of the user's own
//! BYOK configuration: force loopback-only networking, restrict the set of
//! allowed providers, or disable outbound AI entirely. When no policy file is
//! present (or it is malformed), meow falls back cleanly to permissive mode —
//! the user's existing BYOK settings remain fully in effect.
//!
//! All fields are optional. A missing or unreadable file yields `Policy::default()`
//! (permissive). A present but malformed file also falls back to permissive
//! rather than failing hard, so a bad policy never bricks the editor.

use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

/// Path to the optional enterprise policy file: `~/.config/meow/policy.toml`.
pub fn policy_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        let mut p = PathBuf::from(home);
        p.push(".config/meow");
        p.push("policy.toml");
        p
    })
}

/// Parsed enterprise policy. All fields default to permissive (`false` /
/// `None`) when absent.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Policy {
    /// When `true`, overrides the user toggle and forces loopback-only
    /// networking (`localhost`, `127.0.0.1`, `::1`) before any network call.
    pub force_local_only: bool,
    /// When `Some`, only providers whose kind label appears in this list may
    /// be used; any other provider is blocked with a clear policy message.
    pub allowed_providers: Option<Vec<String>>,
    /// When `true`, disables outbound AI turns cleanly with a corporate policy
    /// notice.
    pub disable_ai: bool,
}

impl Policy {
    /// Load the optional policy file from `~/.config/meow/policy.toml`. Missing
    /// or malformed TOML falls back to the permissive default. Never
    /// auto-creates the file.
    pub fn load() -> Self {
        let Some(path) = policy_path() else {
            return Self::default();
        };
        Self::load_from(&path)
    }

    /// Load a policy from an explicit file path (test-friendly; no `HOME`
    /// env var required). Missing or malformed TOML falls back to the
    /// permissive default.
    pub fn load_from(path: &Path) -> Self {
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::default();
        };
        toml::from_str::<Policy>(&contents).unwrap_or_default()
    }

    /// Returns `true` when any policy guardrail is active, i.e. the policy
    /// file is present and imposes at least one restriction.
    pub fn is_active(&self) -> bool {
        self.force_local_only || self.allowed_providers.is_some() || self.disable_ai
    }

    /// Whether the given provider kind label is permitted by the policy.
    /// Returns `true` when there is no allowlist, or when the label is listed.
    pub fn provider_allowed(&self, provider_label: &str) -> bool {
        match &self.allowed_providers {
            None => true,
            Some(list) => list.iter().any(|p| p == provider_label),
        }
    }

    /// A short, corporate-facing notice explaining why AI is unavailable when
    /// `disable_ai` is set.
    pub fn disable_notice(&self) -> Option<String> {
        if self.disable_ai {
            return Some(
                "Outbound AI is disabled by corporate policy (policy.toml). \
                 Contact your IT administrator to re-enable."
                    .to_string(),
            );
        }
        None
    }
}

/// Resolve the effective local-only setting: the policy's `force_local_only`
/// overrides the user's `LunaConfig.local_only` toggle (policy wins).
pub fn effective_local_only(policy: &Policy, user_local_only: bool) -> bool {
    policy.force_local_only || user_local_only
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_policy(dir: &Path, contents: &str) -> PathBuf {
        let path = dir.join("policy.toml");
        fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn missing_file_is_permissive() {
        let dir = std::env::temp_dir().join(format!("meow-policy-missing-{}", std::process::id()));
        let policy = Policy::load_from(&dir.join("policy.toml"));
        assert!(!policy.is_active());
        assert!(!policy.force_local_only);
        assert!(policy.allowed_providers.is_none());
        assert!(!policy.disable_ai);
    }

    #[test]
    fn malformed_toml_falls_back_to_permissive() {
        let dir =
            std::env::temp_dir().join(format!("meow-policy-malformed-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("policy.toml"),
            "force_local_only = not-a-boolean\n[[garbage\n",
        )
        .unwrap();
        let policy = Policy::load_from(&dir.join("policy.toml"));
        assert!(!policy.is_active());
    }

    #[test]
    fn force_local_only() {
        let dir = std::env::temp_dir().join(format!("meow-policy-local-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        write_policy(&dir, "force_local_only = true\n");
        let policy = Policy::load_from(&dir.join("policy.toml"));
        assert!(policy.is_active());
        assert!(policy.force_local_only);
        assert!(effective_local_only(&policy, false));
        // User toggle can't loosen a policy-enforced lock.
        assert!(effective_local_only(&policy, true));
    }

    #[test]
    fn allowed_providers_blocks_and_allows() {
        let dir =
            std::env::temp_dir().join(format!("meow-policy-providers-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        write_policy(&dir, r#"allowed_providers = ["NVIDIA NIM", "Ollama"]"#);
        let policy = Policy::load_from(&dir.join("policy.toml"));
        assert!(policy.is_active());
        assert!(policy.provider_allowed("NVIDIA NIM"));
        assert!(policy.provider_allowed("Ollama"));
        assert!(!policy.provider_allowed("Anthropic"));
        assert!(!policy.provider_allowed("OpenAI Compatible"));
    }

    #[test]
    fn disable_ai() {
        let dir = std::env::temp_dir().join(format!("meow-policy-disable-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        write_policy(&dir, "disable_ai = true\n");
        let policy = Policy::load_from(&dir.join("policy.toml"));
        assert!(policy.is_active());
        assert!(policy.disable_ai);
        let notice = policy
            .disable_notice()
            .expect("a disable notice should exist");
        assert!(notice.contains("policy"));
    }

    #[test]
    fn no_allowlist_allows_every_provider() {
        let dir = std::env::temp_dir().join(format!("meow-policy-none-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        write_policy(&dir, "force_local_only = true\n");
        let policy = Policy::load_from(&dir.join("policy.toml"));
        assert!(policy.provider_allowed("Anthropic"));
        assert!(policy.provider_allowed("Gemini"));
    }
}
