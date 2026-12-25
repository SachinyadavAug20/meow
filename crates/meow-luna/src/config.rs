//! Provider-agnostic LLM configuration.
//!
//! Loaded from `~/.config/meow/luna.toml` with environment-variable fallbacks
//! for API keys. Supports multiple named provider profiles. Never logs or
//! serializes raw API keys into debug output.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

pub use crate::config_defaults::{
    NVIDIA_DEFAULT_BASE_URL, OPENAI_DEFAULT_BASE_URL, ProviderDefaults,
};

/// Configuration file path: `~/.config/meow/luna.toml`.
pub fn config_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        let mut p = PathBuf::from(home);
        p.push(".config/meow/luna.toml");
        p
    })
}

/// Kind of provider: selects the wire protocol and auth scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    OpenAiCompat,
    Anthropic,
    Gemini,
    Ollama,
    Nvidia,
}

impl ProviderKind {
    /// Human-readable label shown in the provider selector pill.
    pub fn label(self) -> &'static str {
        match self {
            ProviderKind::OpenAiCompat => "OpenAI Compatible",
            ProviderKind::Anthropic => "Anthropic",
            ProviderKind::Gemini => "Gemini",
            ProviderKind::Ollama => "Ollama",
            ProviderKind::Nvidia => "NVIDIA NIM",
        }
    }

    /// Environment variable holding the API key (never hardcoded or logged).
    pub fn env_var(self) -> &'static str {
        match self {
            ProviderKind::OpenAiCompat => "OPENAI_API_KEY",
            ProviderKind::Anthropic => "ANTHROPIC_API_KEY",
            ProviderKind::Gemini => "GEMINI_API_KEY",
            ProviderKind::Ollama => "OLLAMA_API_KEY",
            ProviderKind::Nvidia => "NVIDIA_API_KEY",
        }
    }

    /// Default model when none is configured.
    pub fn default_model(self) -> &'static str {
        match self {
            ProviderKind::OpenAiCompat => "gpt-4o-mini",
            ProviderKind::Anthropic => "claude-3-5-sonnet-20241022",
            ProviderKind::Gemini => "gemini-1.5-flash",
            ProviderKind::Ollama => "llama3",
            ProviderKind::Nvidia => "nvidia/nemotron-3.5-super-vl-120b-a12b",
        }
    }
}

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
        }
    }

    /// Resolve the API key from `api_key_env` (or the kind default), falling
    /// back to the provider's canonical env var. Returns `None` when unset.
    /// Ollama is allowed to run with no key (defaults to `""`).
    pub fn api_key(&self) -> Option<String> {
        let var = self.api_key_env.as_deref().unwrap_or(self.kind.env_var());
        match std::env::var(var) {
            Ok(s) if !s.trim().is_empty() => Some(s),
            // Ollama works without an API key.
            _ if self.kind == ProviderKind::Ollama => Some("".to_string()),
            _ => None,
        }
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

/// Top-level runtime config loaded from `luna.toml` + env fallbacks.
#[derive(Clone, Serialize, Deserialize)]
pub struct LunaConfig {
    /// Active profile name. `None` means "not explicitly saved" — in that case
    /// `load()` auto-selects NVIDIA NIM when `NVIDIA_API_KEY` is set, falling
    /// back to `"default"` otherwise.
    pub active: Option<String>,
    /// Named profiles. `"default"` is always present.
    pub profiles: HashMap<String, ProviderProfile>,
}

impl Default for LunaConfig {
    fn default() -> Self {
        let mut profiles = HashMap::new();
        profiles.insert("default".to_string(), ProviderProfile::default());
        profiles.insert(
            "nvidia".to_string(),
            ProviderProfile::new(ProviderKind::Nvidia, ProviderKind::Nvidia.default_model()),
        );
        Self {
            active: None,
            profiles,
        }
    }
}

impl std::fmt::Debug for LunaConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LunaConfig")
            .field("active", &self.active)
            .field(
                "profiles",
                &self
                    .profiles
                    .iter()
                    .map(|(name, p)| (name, &p.api_key_env))
                    .collect::<Vec<_>>(),
            )
            .finish()
    }
}

impl LunaConfig {
    /// Load `~/.config/meow/luna.toml` if present and valid, else defaults.
    ///
    /// When no explicit `active` profile was saved and `NVIDIA_API_KEY` is set
    /// in the environment, automatically select the `"nvidia"` profile so the
    /// user can start chatting with Nemotron 3.5 Super VL with zero config.
    pub fn load() -> Self {
        let mut cfg = if let Some(path) = config_path()
            && let Ok(contents) = std::fs::read_to_string(&path)
            && let Ok(parsed) = toml::from_str::<LunaConfig>(&contents)
        {
            parsed
        } else {
            Self::default()
        };
        // Smart startup auto-selection: only when the user has not explicitly
        // saved an active profile and an NVIDIA API key is available.
        if cfg.active.is_none() && std::env::var("NVIDIA_API_KEY").is_ok() {
            cfg.active = Some("nvidia".to_string());
        } else if cfg.active.is_none() {
            cfg.active = Some("default".to_string());
        }
        cfg
    }

    /// Resolve the active profile's API key from the environment. Never
    /// returned by any `Debug`/`Display` impl.
    pub fn api_key(&self) -> Option<String> {
        self.profiles
            .get(self.active.as_deref().unwrap_or("default"))
            .and_then(|p| p.api_key())
    }

    /// Masked key for UI display, e.g. `sk-…1234`.
    pub fn api_key_masked(&self) -> Option<String> {
        self.api_key().as_deref().map(Self::mask_key)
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

    /// Active profile.
    pub fn profile(&self) -> Option<&ProviderProfile> {
        self.profiles
            .get(self.active.as_deref().unwrap_or("default"))
    }

    /// Save config to `~/.config/meow/luna.toml` atomically (unique temp file
    /// + rename) so a crash never leaves a half-written config.
    pub fn save(&self) -> std::io::Result<()> {
        if let Some(path) = config_path() {
            let Some(parent) = path.parent() else {
                return Ok(());
            };
            std::fs::create_dir_all(parent)?;
            let contents =
                toml::to_string_pretty(self).map_err(|e| std::io::Error::other(e.to_string()))?;
            // Unique temp file in the same directory, then atomic rename.
            let pid = std::process::id();
            let n = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let temp = parent.join(format!(".luna.toml.{pid}.{n}.tmp"));
            std::fs::write(&temp, &contents)?;
            std::fs::rename(&temp, &path)?;
        }
        Ok(())
    }

    /// Add or replace a named profile.
    pub fn set_profile(&mut self, name: impl Into<String>, profile: ProviderProfile) {
        self.profiles.insert(name.into(), profile);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_has_default_profile() {
        let cfg = LunaConfig::default();
        assert_eq!(cfg.active.as_deref(), None);
        assert!(cfg.profiles.contains_key("default"));
        assert!(cfg.profiles.contains_key("nvidia"));
    }

    #[test]
    fn provider_env_vars() {
        assert_eq!(ProviderKind::Anthropic.env_var(), "ANTHROPIC_API_KEY");
        assert_eq!(ProviderKind::Gemini.env_var(), "GEMINI_API_KEY");
        assert_eq!(ProviderKind::OpenAiCompat.env_var(), "OPENAI_API_KEY");
        assert_eq!(ProviderKind::Ollama.env_var(), "OLLAMA_API_KEY");
    }

    #[test]
    fn api_key_masking() {
        let key = "sk-1234567890abcdef";
        let masked = LunaConfig::mask_key(key);
        assert!(masked.starts_with("sk-"));
        assert!(masked.ends_with("cdef"));
        assert_eq!(LunaConfig::mask_key("abc"), "••••");
    }
}
