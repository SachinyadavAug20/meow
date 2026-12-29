//! A single named provider profile (model, base URL, API key source).
//!
//! Split out of `config.rs` to keep both files under the 300 LOC cap.

use crate::config::ProviderKind;
use crate::config_defaults::ProviderDefaults;
use serde::{Deserialize, Serialize};

/// A single named provider profile.
#[derive(Clone, Serialize, Deserialize)]
pub struct ProviderProfile {
    pub kind: ProviderKind,
    pub model: String,
    /// Base URL override for OpenAI-compatible / Ollama endpoints.
    pub base_url: Option<String>,
    pub temperature: f32,
    pub max_tokens: u32,
    /// Env var name supplying the API key (defaults to `kind.env_var()`).
    pub api_key_env: Option<String>,
    /// Persisted API key (user-entered via BYOK settings). Stored on disk with
    /// `0600` permissions and never logged or serialized in debug output.
    #[serde(default)]
    pub api_key: Option<String>,
}

impl std::fmt::Debug for ProviderProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderProfile")
            .field("kind", &self.kind)
            .field("model", &self.model)
            .field("base_url", &self.base_url)
            .field("temperature", &self.temperature)
            .field("max_tokens", &self.max_tokens)
            .field("api_key_env", &self.api_key_env.as_deref().map(|_| "***"))
            .field("api_key", &self.api_key.as_deref().map(|_| "***"))
            .finish()
    }
}

impl ProviderProfile {
    pub fn new(kind: ProviderKind, model: impl Into<String>) -> Self {
        Self {
            kind,
            model: model.into(),
            base_url: ProviderDefaults::base_url(kind).map(|s| s.to_string()),
            temperature: ProviderDefaults::temperature(kind),
            max_tokens: ProviderDefaults::max_tokens(kind),
            api_key_env: None,
            api_key: None,
        }
    }

    /// Resolve the API key: the persisted `api_key` takes precedence, then the
    /// `api_key_env` environment variable (or the kind default). Returns
    /// `None` when unset. Ollama is allowed to run with no key (defaults to
    /// `""`).
    pub fn resolved_api_key(&self) -> Option<String> {
        if let Some(k) = self.api_key.as_deref()
            && !k.trim().is_empty()
        {
            return Some(k.to_string());
        }
        let var = self.api_key_env.as_deref().unwrap_or(self.kind.env_var());
        match std::env::var(var) {
            Ok(s) if !s.trim().is_empty() => Some(s),
            // Ollama works without an API key.
            _ if self.kind == ProviderKind::Ollama => Some("".to_string()),
            _ => None,
        }
    }

    /// Backwards-compatible alias: resolve from env var only (used by callers
    /// that should not see the persisted key).
    pub fn api_key(&self) -> Option<String> {
        let var = self.api_key_env.as_deref().unwrap_or(self.kind.env_var());
        match std::env::var(var) {
            Ok(s) if !s.trim().is_empty() => Some(s),
            // Ollama works without an API key.
            _ if self.kind == ProviderKind::Ollama => Some("".to_string()),
            _ => None,
        }
    }

    /// Masked key for UI display, e.g. `sk-…1234` or `••••`. Never returns the
    /// full key.
    pub fn api_key_masked(&self) -> Option<String> {
        self.resolved_api_key().as_deref().map(Self::mask_key)
    }

    fn mask_key(key: &str) -> String {
        let nchars = key.chars().count();
        if nchars <= 8 {
            return "••••".to_string();
        }
        let start: String = key.chars().take(4).collect();
        let end: String = key
            .chars()
            .rev()
            .take(4)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        format!("{start}…{end}")
    }

    /// Effective base URL (defaults per kind).
    pub fn base_url(&self) -> &str {
        self.base_url
            .as_deref()
            .or_else(|| ProviderDefaults::base_url(self.kind))
            .unwrap_or("")
    }
}

impl Default for ProviderProfile {
    fn default() -> Self {
        Self::new(
            ProviderKind::OpenAiCompat,
            ProviderKind::OpenAiCompat.default_model(),
        )
    }
}
