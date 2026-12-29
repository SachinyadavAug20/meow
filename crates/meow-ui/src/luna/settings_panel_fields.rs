//! BYOK settings field renderers: secure API key field, Local-Only toggle,
//! and Test Connection button. Split out of `settings_panel.rs` to keep both
//! files under the 300 LOC cap.

use gpui::prelude::FluentBuilder;
use gpui::{Background, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    luna::settings_panel_provider::render_settings_field, theme::Theme, tokens::*, view::EditorView,
};

/// Secure API key field: masked value with Show/Hide toggle and Clear button.
pub(crate) fn render_api_key_field(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &EditorView,
) -> Div {
    let revealed = !view.luna_ui.settings_api_key_hidden;
    let has_stored = !view.luna_ui.settings_api_key.is_empty()
        || view
            .luna
            .config
            .profile()
            .map(|p| p.api_key.is_some())
            .unwrap_or(false);
    let display = if revealed {
        view.luna_ui.settings_api_key.clone()
    } else if has_stored {
        "••••••••".to_string()
    } else {
        String::new()
    };
    let focus = view.luna_ui.settings_focus == 3;

    let toggle_label = if revealed { "Hide" } else { "Show" };
    let field = render_settings_field(cx, theme, view, "API Key", &display, Some("sk-…"), 3, focus);

    let toggle = div()
        .w(px(26.0))
        .h(px(26.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(toggle_label)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.luna_ui.settings_api_key_hidden = !this.luna_ui.settings_api_key_hidden;
                mut_cx.notify();
            }),
        );

    let clear = div()
        .w(px(26.0))
        .h(px(26.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child("×")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.luna_ui.settings_api_key.clear();
                this.luna_ui.settings_api_key_cleared = true;
                this.luna_ui.settings_api_key_hidden = true;
                mut_cx.notify();
            }),
        );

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
                .child("API Key"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .cursor_text()
                .rounded_none()
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(if focus {
                    Background::from(gpui::rgb(theme.bg_hover))
                } else {
                    Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(if focus {
                    theme.accent
                } else {
                    theme.border_subtle
                }))
                .child(field)
                .child(toggle)
                .child(clear)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        this.luna_ui.settings_focus = 3;
                        mut_cx.notify();
                    }),
                ),
        )
}

/// Local-Only Mode toggle: when enabled, only loopback hosts are reachable.
pub(crate) fn render_local_only_toggle(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &EditorView,
    is_local_only: bool,
) -> Div {
    let label = if is_local_only {
        "Local-Only Mode (loopback only)"
    } else {
        "Local-Only Mode (off)"
    };
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_SM))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .bg(if is_local_only {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_UI))
        .text_color(if is_local_only {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_primary)
        })
        .child(
            div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded_none()
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .bg(if is_local_only {
                    Background::from(gpui::rgb(theme.accent_fg()))
                } else {
                    Background::from(gpui::transparent_black())
                })
                .flex()
                .items_center()
                .justify_center()
                .when(is_local_only, |this| this.child("✓").text_size(px(10.0))),
        )
        .child(label)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.luna_ui.settings_local_only = !this.luna_ui.settings_local_only;
                mut_cx.notify();
            }),
        )
}

/// "Test Connection" button: validates Local-Only Mode + API key and reports
/// crisp status + latency.
pub(crate) fn render_test_connection_button(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &EditorView,
) -> Div {
    let testing = _view.luna_ui.settings_connection_testing;
    let status = _view.luna_ui.settings_connection_status.as_deref();
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_SM))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .bg(if testing {
            Background::from(gpui::rgb(theme.bg_hover))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_UI))
        .text_color(gpui::rgb(theme.fg_primary))
        .child(
            div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(if testing {
                    "Testing…"
                } else {
                    "Test Connection"
                }),
        )
        .when_some(status, |this, status| {
            this.child(
                div()
                    .text_size(px(TEXT_MICRO))
                    .text_color(if status.starts_with("Connected") {
                        gpui::rgb(theme.success)
                    } else {
                        gpui::rgb(theme.error)
                    })
                    .child(status.to_string()),
            )
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                if this.luna_ui.settings_connection_testing {
                    return;
                }
                this.luna_ui.settings_connection_testing = true;
                this.luna_ui.settings_connection_status = None;
                mut_cx.notify();
                let result = this.luna.test_connection();
                this.luna_ui.settings_connection_testing = false;
                this.luna_ui.settings_connection_status = Some(match result {
                    Ok(msg) => format!("Connected · {msg}"),
                    Err(e) => e,
                });
                mut_cx.notify();
            }),
        )
}
