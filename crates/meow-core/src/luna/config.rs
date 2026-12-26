//! Provider-agnostic LLM configuration data model.
//!
//! Pure Rust, zero GUI dependencies. Lives in `meow-core` so the config can be
//! serialized to `~/.config/meow/luna.toml` without touching the UI layer.

use serde::{Deserialize, Serialize};

/// Supported LLM providers. OpenAI-compatible covers OpenAI itself plus any
/// OpenAI-shaped endpoint (OpenRouter, Groq, Ollama's `/v1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LlmProvider {
    OpenAI,
    Anthropic,
    Gemini,
}

impl LlmProvider {
    /// Human-readable label shown in the provider selector pill.
    pub fn label(self) -> &'static str {
        match self {
            LlmProvider::OpenAI => "OpenAI",
            LlmProvider::Anthropic => "Anthropic",
            LlmProvider::Gemini => "Gemini",
        }
    }

    /// Environment variable holding the API key (never hardcoded or logged).
    pub fn env_var(self) -> &'static str {
        match self {
            LlmProvider::OpenAI => "OPENAI_API_KEY",
            LlmProvider::Anthropic => "ANTHROPIC_API_KEY",
            LlmProvider::Gemini => "GEMINI_API_KEY",
        }
    }

    /// Default model when none is configured.
    pub fn default_model(self) -> &'static str {
        match self {
            LlmProvider::OpenAI => "gpt-4o-mini",
            LlmProvider::Anthropic => "claude-3-5-sonnet-20241022",
            LlmProvider::Gemini => "gemini-1.5-flash",
        }
    }
}

/// Default base URL for OpenAI-compatible endpoints (overridable in luna.toml).
pub const OPENAI_DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";

/// Runtime LLM configuration. Loaded from `~/.config/meow/luna.toml` with
/// environment-variable API keys taking precedence. Never serializes the raw
/// key to disk in plaintext by design — the file stores only provider/model;
/// the key must come from the environment (or be set at runtime).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LunaConfig {
    pub provider: LlmProvider,
    pub model: String,
    /// Base URL override for OpenAI-compatible providers (OpenRouter, Groq,
    /// local Ollama `http://localhost:11434/v1`).
    pub base_url: Option<String>,
    pub temperature: f32,
    pub max_tokens: u32,
}

impl Default for LunaConfig {
    fn default() -> Self {
        Self {
            provider: LlmProvider::OpenAI,
            model: LlmProvider::OpenAI.default_model().to_string(),
            base_url: None,
            temperature: 0.2,
            max_tokens: 4096,
        }
    }
}

impl LunaConfig {
    /// Resolve the API key from the environment. Returns `None` when no key is
    /// configured, in which case the UI shows a setup card.
    pub fn api_key(&self) -> Option<String> {
        std::env::var(self.provider.env_var()).ok()
    }

    /// Masked key for UI display, e.g. `sk-…1234`.
    pub fn api_key_masked(&self) -> Option<String> {
        self.api_key().as_deref().map(Self::mask_key)
    }

    fn mask_key(key: &str) -> String {
        let count = key.chars().count();
        if count <= 8 {
            return "••••".to_string();
        }
        let start: String = key.chars().take(4).collect();
        let tail: Vec<char> = key.chars().rev().take(4).collect();
        let end: String = tail.into_iter().rev().collect();
        format!("{start}…{end}")
    }

    /// Effective base URL for OpenAI-compatible providers.
    pub fn base_url(&self) -> &str {
        self.base_url.as_deref().unwrap_or(OPENAI_DEFAULT_BASE_URL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_provider_and_model() {
        let cfg = LunaConfig::default();
        assert!(!cfg.model.is_empty());
        assert_eq!(cfg.provider, LlmProvider::OpenAI);
    }

    #[test]
    fn provider_label_and_env_var() {
        assert_eq!(LlmProvider::Anthropic.label(), "Anthropic");
        assert_eq!(LlmProvider::Anthropic.env_var(), "ANTHROPIC_API_KEY");
        assert_eq!(LlmProvider::Gemini.env_var(), "GEMINI_API_KEY");
    }

    #[test]
    fn api_key_masking() {
        let key = "sk-1234567890abcdef";
        let masked = LunaConfig::mask_key(key);
        assert!(masked.starts_with("sk-"));
        assert!(masked.ends_with("cdef"));
        assert!(masked.contains("…"));
        // Short keys are fully masked.
        assert_eq!(LunaConfig::mask_key("abc"), "••••");
        // Multi-byte UTF-8 keys never panic.
        assert_eq!(LunaConfig::mask_key("🦀🔑🔒🧪abcdefgh"), "🦀🔑🔒🧪…efgh");
    }
}
