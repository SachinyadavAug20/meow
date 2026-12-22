//! Default constants and per-provider defaults for LLM configuration.
//! Split out of `config.rs` to keep both files under the 300 LOC cap.

use crate::config::ProviderKind;

/// Default base URL for OpenAI-compatible endpoints (overridable in luna.toml).
pub const OPENAI_DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";

/// Default base URL for NVIDIA NIM (OpenAI-compatible chat completions).
pub const NVIDIA_DEFAULT_BASE_URL: &str = "https://integrate.api.nvidia.com/v1";

/// Defaults per provider kind.
pub struct ProviderDefaults;

impl ProviderDefaults {
    pub fn temperature(kind: ProviderKind) -> f32 {
        match kind {
            ProviderKind::OpenAiCompat => 0.2,
            ProviderKind::Anthropic => 0.2,
            ProviderKind::Gemini => 0.2,
            ProviderKind::Ollama => 0.7,
            ProviderKind::Nvidia => 0.2,
        }
    }

    pub fn max_tokens(kind: ProviderKind) -> u32 {
        match kind {
            ProviderKind::OpenAiCompat => 4096,
            ProviderKind::Anthropic => 4096,
            ProviderKind::Gemini => 4096,
            ProviderKind::Ollama => 2048,
            ProviderKind::Nvidia => 8192,
        }
    }

    pub fn base_url(kind: ProviderKind) -> Option<&'static str> {
        match kind {
            ProviderKind::OpenAiCompat => Some(OPENAI_DEFAULT_BASE_URL),
            ProviderKind::Anthropic => None,
            ProviderKind::Gemini => None,
            ProviderKind::Ollama => Some("http://localhost:11434/v1"),
            ProviderKind::Nvidia => Some(NVIDIA_DEFAULT_BASE_URL),
        }
    }
}
