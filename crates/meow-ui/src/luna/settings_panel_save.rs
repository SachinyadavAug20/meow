//! Persistence for the BYOK settings panel.
//!
//! Split out of `settings_panel.rs` to keep both files under the 300 LOC cap.

use crate::view::EditorView;
use gpui::Context;
use meow_engine::luna::{ProviderKind, ProviderProfile};

/// Persist the edited profile (model, base URL, env var, persisted API key,
/// Local-Only Mode) to `~/.config/meow/luna.toml` with `0600` permissions.
pub(crate) fn save_settings(this: &mut EditorView, mut_cx: &mut Context<EditorView>) {
    let mut config = this.luna.config.clone();
    let mut profile = ProviderProfile::new(
        match this.luna_ui.settings_provider_idx {
            0 => ProviderKind::OpenAiCompat,
            1 => ProviderKind::Anthropic,
            2 => ProviderKind::Gemini,
            3 => ProviderKind::Ollama,
            4 => ProviderKind::Nvidia,
            _ => ProviderKind::OpenAiCompat,
        },
        this.luna_ui.settings_model.clone(),
    );
    profile.base_url = if this.luna_ui.settings_base_url.is_empty() {
        None
    } else {
        Some(this.luna_ui.settings_base_url.clone())
    };
    profile.api_key_env = if this.luna_ui.settings_api_key_env.is_empty() {
        None
    } else {
        Some(this.luna_ui.settings_api_key_env.clone())
    };
    // Persisted API key: cleared explicitly, overwritten with a new key, or
    // left unchanged when the field was left empty.
    if this.luna_ui.settings_api_key_cleared {
        profile.api_key = None;
    } else if !this.luna_ui.settings_api_key.is_empty() {
        profile.api_key = Some(this.luna_ui.settings_api_key.clone());
    }
    config.local_only = this.luna_ui.settings_local_only;
    config.set_profile("default".to_string(), profile);
    if let Err(e) = config.save() {
        this.luna.error = Some(format!("failed to save: {e}"));
        this.luna_ui
            .settings_status
            .replace(format!("Save failed: {e}"));
    } else {
        this.luna.config = config;
        this.luna_ui.settings_status.replace("Saved".to_string());
    }
    mut_cx.notify();
}
