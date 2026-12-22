//! Provider selector UI for the BYOK settings panel. Split out of
//! `settings_panel.rs` to keep both files under the 300 LOC cap.

use gpui::{
    Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{ProviderKind, ProviderProfile};

/// Compute the default (model, base_url, api_key_env) for a provider kind.
pub(crate) fn provider_defaults(kind: ProviderKind) -> (String, String, String) {
    let p = ProviderProfile::new(kind, kind.default_model());
    let base_url = p.base_url().to_string();
    (p.model, base_url, kind.env_var().to_string())
}

/// Provider selector row: one chip per provider. Clicking a chip auto-fills the
/// model, base URL, and API key env var from that provider's defaults.
pub(crate) fn render_provider_field(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &EditorView,
) -> Div {
    let providers: &[(ProviderKind, &'static str)] = &[
        (ProviderKind::OpenAiCompat, "OpenAI Compatible"),
        (ProviderKind::Anthropic, "Anthropic"),
        (ProviderKind::Gemini, "Gemini"),
        (ProviderKind::Ollama, "Ollama"),
        (ProviderKind::Nvidia, "NVIDIA NIM"),
    ];
    let idx = view.luna_ui.settings_provider_idx.min(providers.len() - 1);

    let chips: Vec<Div> = providers
        .iter()
        .enumerate()
        .map(|(i, (kind, label))| {
            let active = i == idx;
            let (model, base_url, env_var) = provider_defaults(*kind);
            let mut chip = div()
                .flex()
                .items_center()
                .justify_center()
                .rounded_none()
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .text_size(px(10.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .cursor_pointer()
                .child(*label)
                .text_color(if active {
                    gpui::rgb(theme.accent_fg())
                } else {
                    gpui::rgb(theme.fg_primary)
                })
                .bg(if active {
                    Background::from(gpui::rgb(theme.accent))
                } else {
                    Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle));
            chip = chip.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, mut_cx| {
                    this.luna_ui.settings_provider_idx = i;
                    this.luna_ui.settings_model = model.clone();
                    this.luna_ui.settings_base_url = base_url.clone();
                    this.luna_ui.settings_api_key_env = env_var.clone();
                    mut_cx.notify();
                }),
            );
            chip
        })
        .collect();

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child("Provider"),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(SPACE_XS))
                .children(chips),
        )
}
