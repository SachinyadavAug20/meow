//! Compact BYOK settings panel inside the Luna dock. Edits the active provider
//! profile so Luna works with any LLM API key without restarting meow.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{ProviderKind, ProviderProfile};

/// Compact BYOK settings panel shown when `view.luna_settings_open` is true.
pub(crate) fn render_luna_settings(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let providers = [
        ProviderKind::OpenAiCompat,
        ProviderKind::Anthropic,
        ProviderKind::Gemini,
        ProviderKind::Ollama,
    ];
    let idx = view
        .luna_settings_provider_idx
        .clamp(0, providers.len() - 1);
    let kind = providers[idx];

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .text_size(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_SM))
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("BYOK settings")
                .child(div().flex_1())
                .child(
                    div()
                        .w(px(24.0))
                        .h(px(24.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .rounded_none()
                        .child(crate::icons::close_icon(14.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.luna_settings_open = false;
                                cx.notify();
                            }),
                        ),
                ),
        )
        .child(setting_row(
            theme,
            "Provider",
            kind.label(),
            true,
            view.luna_settings_focus == 0,
        ))
        .child(setting_row(
            theme,
            "Model",
            &view.luna_settings_model,
            false,
            view.luna_settings_focus == 1,
        ))
        .child(setting_row(
            theme,
            "Base URL",
            &view.luna_settings_base_url,
            false,
            view.luna_settings_focus == 2,
        ))
        .child(setting_row(
            theme,
            "API key env",
            &view.luna_settings_api_key_env,
            false,
            view.luna_settings_focus == 3,
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_MD))
                .pt(px(SPACE_MD))
                .border_t_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_MD))
                        .py(px(SPACE_XS))
                        .text_size(px(12.0))
                        .text_color(gpui::rgb(theme.foreground))
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                        .child("Save")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                save_luna_settings(this, kind);
                                this.luna_settings_open = false;
                                mut_cx.notify();
                            }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_MD))
                        .py(px(SPACE_XS))
                        .text_size(px(12.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .child("Cancel")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.luna_settings_open = false;
                                cx.notify();
                            }),
                        ),
                ),
        )
}

/// One settings row: label + editable value.
fn setting_row(theme: &Theme, label: &str, value: &str, readonly: bool, focused: bool) -> Div {
    let _ = readonly;
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(label.to_string()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(if focused {
                    gpui::Background::from(gpui::rgb(theme.bg_elevated))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(if focused {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.border_subtle)
                })
                .rounded_none()
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.foreground))
                .child(value.to_string()),
        )
}

/// Persist the edited settings into the active provider profile.
pub(crate) fn save_luna_settings(view: &mut EditorView, kind: ProviderKind) {
    let mut profile = ProviderProfile::new(kind, view.luna_settings_model.clone());
    profile.base_url = Some(view.luna_settings_base_url.clone());
    profile.api_key_env = Some(view.luna_settings_api_key_env.clone());
    view.luna.config.set_profile("default", profile);
    view.luna.config.active = "default".to_string();
    // Rebuild the session under the new provider.
    let p = view.luna.config.profile().cloned().unwrap_or_default();
    view.luna.session = meow_engine::luna::ChatSession::new(p.kind.label(), p.model);
}
