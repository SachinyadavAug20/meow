//! BYOK Settings panel for the Luna dock.
//!
//! Inline drawer toggled from the header gear icon. Edits provider profile
//! (model, base URL, API key env var + persisted key) and persists to
//! `~/.config/meow/luna.toml` with `0600` permissions. Sharp `0px`
//! architectural grid everywhere (`rounded_none`). Never displays or logs a
//! raw API key — only a masked form (`sk-…1234`).

use gpui::prelude::FluentBuilder;
use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    icons::close_icon,
    luna::settings_panel_provider::{render_provider_field, render_settings_field},
    theme::Theme,
    tokens::*,
    view::EditorView,
};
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

    // Populate the editable buffers from config exactly once when the panel
    // opens, so the user sees their current provider/model/key state.
    if !view.luna_ui.settings_populated {
        populate_settings_buffers(view);
        view.luna_ui.settings_populated = true;
    }

    let config = &view.luna.config;
    let profile = config.profile().cloned().unwrap_or_default();
    let settings_status = view.luna_ui.settings_status.as_deref();
    let is_local_only = view.luna_ui.settings_local_only;

    let env_badge = if profile.api_key.is_none()
        && config
            .profile()
            .and_then(|p| p.resolved_api_key())
            .is_some()
    {
        let env = profile
            .api_key_env
            .as_deref()
            .unwrap_or(profile.kind.env_var())
            .to_string();
        Some(format!("Using env: {env}"))
    } else {
        None
    };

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
                                close_settings(this, mut_cx);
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
        .child(crate::luna::settings_panel_fields::render_api_key_field(
            cx, theme, view,
        ))
        .when(env_badge.is_some(), |this| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_XS))
                    .px(px(SPACE_SM))
                    .py(px(SPACE_XS))
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child(env_badge.unwrap()),
            )
        })
        .child(
            crate::luna::settings_panel_fields::render_local_only_toggle(
                cx,
                theme,
                view,
                is_local_only,
            ),
        )
        .child(crate::luna::settings_panel_fields::render_test_connection_button(cx, theme, view))
        .child(render_save_cancel(cx, theme, view))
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

/// Close the settings panel and reset population state so the next open
/// re-populates from config.
fn close_settings(this: &mut EditorView, mut_cx: &mut gpui::Context<EditorView>) {
    this.luna_ui.settings_open = false;
    this.luna_ui.settings_populated = false;
    this.luna_ui.settings_connection_status = None;
    mut_cx.stop_propagation();
    mut_cx.notify();
}

/// Populate editable settings buffers from the active config profile.
fn populate_settings_buffers(view: &mut EditorView) {
    let config = &view.luna.config;
    let profile = config.profile().cloned().unwrap_or_default();
    view.luna_ui.settings_model = profile.model.clone();
    view.luna_ui.settings_base_url = profile.base_url().to_string();
    view.luna_ui.settings_api_key_env = profile
        .api_key_env
        .clone()
        .unwrap_or_else(|| profile.kind.env_var().to_string());
    view.luna_ui.settings_api_key = profile.api_key.clone().unwrap_or_default();
    view.luna_ui.settings_api_key_hidden = true;
    view.luna_ui.settings_api_key_cleared = false;
    view.luna_ui.settings_local_only = config.local_only;
}

/// Save / Cancel row. Persists the profile (incl. persisted API key and
/// Local-Only Mode) to `~/.config/meow/luna.toml` with `0600` permissions.
fn render_save_cancel(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &EditorView,
) -> Div {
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
                        crate::luna::settings_panel_save::save_settings(this, mut_cx);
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
                        close_settings(this, mut_cx);
                    }),
                ),
        )
}
