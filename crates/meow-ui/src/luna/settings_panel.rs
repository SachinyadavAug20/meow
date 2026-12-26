//! BYOK Settings panel for the Luna dock.
//!
//! Inline drawer toggled from the header gear icon. Edits provider profile
//! (model, base URL, API key env var) and persists to `~/.config/meow/luna.toml`.
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::prelude::FluentBuilder;
use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    icons::close_icon, luna::settings_panel_provider::render_provider_field, theme::Theme,
    tokens::*, view::EditorView,
};
use meow_engine::luna::{ProviderKind, ProviderProfile};

/// Render the inline BYOK settings panel inside the Luna dock.
/// Returns an empty div when `settings_open` is false.
pub(crate) fn render_settings_panel(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.luna_ui.settings_open {
        return div();
    }

    let _profile = view.luna.config.profile().cloned().unwrap_or_default();
    let settings_status = view.luna_ui.settings_status.as_deref();

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(11.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("BYOK Settings")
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
                        .child(close_icon(14.0))
                        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                mut_cx.stop_propagation();
                                this.luna_ui.settings_open = false;
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
        .child(render_provider_field(cx, theme, view))
        .child(render_settings_field(
            cx,
            theme,
            view,
            "Model",
            &view.luna_ui.settings_model,
            Some("e.g. gpt-4o-mini"),
            0,
            view.luna_ui.settings_focus == 0,
        ))
        .child(render_settings_field(
            cx,
            theme,
            view,
            "Base URL",
            &view.luna_ui.settings_base_url,
            Some("e.g. https://api.openai.com/v1"),
            1,
            view.luna_ui.settings_focus == 1,
        ))
        .child(render_settings_field(
            cx,
            theme,
            view,
            "API Key Env Var",
            &view.luna_ui.settings_api_key_env,
            Some("e.g. OPENAI_API_KEY"),
            2,
            view.luna_ui.settings_focus == 2,
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_SM))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_MD))
                        .py(px(SPACE_XS))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.accent_fg()))
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .child("Save")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                mut_cx.stop_propagation();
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
                                profile.api_key_env =
                                    if this.luna_ui.settings_api_key_env.is_empty() {
                                        None
                                    } else {
                                        Some(this.luna_ui.settings_api_key_env.clone())
                                    };
                                config.set_profile("default".to_string(), profile);
                                if let Err(e) = config.save() {
                                    this.luna.error = Some(format!("failed to save: {e}"));
                                    this.luna_ui
                                        .settings_status
                                        .replace(format!("Save failed: {e}"));
                                } else {
                                    // Hot-reload: rebuild the engine's profile.
                                    this.luna.config = config;
                                    this.luna_ui.settings_status.replace("Saved".to_string());
                                }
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
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .child("Cancel")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                mut_cx.stop_propagation();
                                this.luna_ui.settings_open = false;
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
        // Inline "Saved" / error feedback shown after a save attempt.
        .when(settings_status.is_some(), |this| {
            let status = settings_status.unwrap_or("");
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_XS))
                    .px(px(SPACE_SM))
                    .py(px(SPACE_XS))
                    .text_size(px(TEXT_MICRO))
                    .text_color(if status == "Saved" {
                        gpui::rgb(theme.fg_primary)
                    } else {
                        gpui::rgb(theme.error)
                    })
                    .child(status.to_string()),
            )
        })
}

/// One settings field: label + value display.
/// `focus_index` maps to `luna_ui.settings_focus`; `is_focused` shows an active
/// border. Clicking the field sets focus. When `value` is empty and the field
/// is not focused, `placeholder` is shown in muted text.
#[allow(clippy::too_many_arguments)]
fn render_settings_field(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &EditorView,
    label: &'static str,
    value: &str,
    placeholder: Option<&'static str>,
    focus_index: usize,
    is_focused: bool,
) -> Div {
    let _ = (label, focus_index);
    let border_color = if is_focused {
        theme.accent
    } else {
        theme.border_subtle
    };
    let bg = if is_focused {
        gpui::Background::from(gpui::rgb(theme.bg_hover))
    } else {
        gpui::Background::from(gpui::rgb(theme.bg_panel))
    };
    let show_placeholder = value.is_empty() && !is_focused;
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
                .child(label),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .cursor_pointer()
                .rounded_none()
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(bg)
                .border_1()
                .border_color(gpui::rgb(border_color))
                .text_size(px(11.0))
                .text_color(if show_placeholder {
                    gpui::rgb(theme.fg_muted)
                } else {
                    gpui::rgb(theme.foreground)
                })
                .child(if show_placeholder {
                    placeholder.unwrap_or("").to_string()
                } else {
                    value.to_string()
                })
                .child(div().flex_1())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.luna_ui.settings_focus = focus_index;
                        mut_cx.notify();
                    }),
                ),
        )
}
