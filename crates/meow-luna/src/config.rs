//! Provider-agnostic LLM configuration.
//!
//! Loaded from `~/.config/meow/luna.toml` with environment-variable fallbacks
//! for API keys. Supports multiple named provider profiles. Never logs or
//! serializes raw API keys into debug output.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::provider_profile::ProviderProfile;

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

/// Top-level runtime config loaded from `luna.toml` + env fallbacks.
#[derive(Clone, Serialize, Deserialize)]
pub struct LunaConfig {
    /// Active profile name. `None` means "not explicitly saved" — in that case
    /// `load()` auto-selects NVIDIA NIM when `NVIDIA_API_KEY` is set, falling
    /// back to `"default"` otherwise.
    pub active: Option<String>,
    /// Named profiles. `"default"` is always present.
    pub profiles: HashMap<String, ProviderProfile>,
    /// When `true`, only loopback hosts (`localhost`, `127.0.0.1`, `::1`) may
    /// be contacted. Enforced at the provider/client boundary before any
    /// network call is attempted (Local-Only / offline Ollama mode).
    #[serde(default)]
    pub local_only: bool,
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
            local_only: false,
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

    /// Resolve the active profile's API key: persisted key takes precedence,
    /// then the environment variable. Never returned by any `Debug`/`Display`
    /// impl.
    pub fn api_key(&self) -> Option<String> {
        self.profiles
            .get(self.active.as_deref().unwrap_or("default"))
            .and_then(|p| p.resolved_api_key())
    }

    /// Masked key for UI display, e.g. `sk-…1234` or `••••`. Never returns the
    /// full key.
    pub fn api_key_masked(&self) -> Option<String> {
        self.api_key().as_deref().map(Self::mask_key)
    }

    /// Whether the active profile has any usable API key (persisted or env).
    pub fn is_configured(&self) -> bool {
        self.api_key().is_some()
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
            // Restrict to owner read/write only (0600 on Unix) so a
            // persisted BYOK key is not readable by other users.
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&temp, std::fs::Permissions::from_mode(0o600))?;
            }
            std::fs::rename(&temp, &path)?;
        }
        Ok(())
    }

    /// Whether Local-Only Mode is enabled: only loopback hosts may be
    /// contacted. Enforced at the provider/client boundary.
    pub fn is_local_only(&self) -> bool {
        self.local_only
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
        assert!(!cfg.local_only);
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

    #[test]
    fn persisted_key_takes_precedence_over_env() {
        let mut p = ProviderProfile::new(ProviderKind::OpenAiCompat, "gpt-4o-mini");
        p.api_key = Some("sk-livedkey1234".to_string());
        assert_eq!(p.resolved_api_key().as_deref(), Some("sk-livedkey1234"));
        assert_eq!(p.api_key_masked().as_deref(), Some("sk-l…1234"));
    }
}
