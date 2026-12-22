//! Luna dock header: title, provider/model pill, token counter, New /
//! Settings / Close icon buttons — all on the sharp `0px` grid.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    icons::{cat_paw_icon, close_icon, plus_icon, settings_icon},
    theme::Theme,
    tokens::*,
    view::EditorView,
};
use meow_engine::luna::{ChatSession, LunaMode, ProviderKind};

/// Header: title, provider/model pill, token counter, New / Settings / Close.
pub(crate) fn render_luna_header(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    streaming: bool,
    tokens: u32,
    view: &mut EditorView,
) -> Div {
    let profile = view.luna.config.profile().cloned().unwrap_or_default();

    div()
        .flex()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .rounded_none()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .child(cat_paw_icon(16.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(theme.foreground))
                        .child("luna"),
                ),
        )
        .child(div().flex_1())
        .child(
            // Provider / model selector pill — opens the BYOK settings panel.
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(if streaming {
                    gpui::Background::from(gpui::rgb(theme.bg_elevated))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_hover))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .cursor_pointer()
                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.luna_ui.settings_open = true;
                        this.luna_ui.settings_focus = 0;
                        let p = this.luna.config.profile().cloned().unwrap_or_default();
                        this.luna_ui.settings_provider_idx = provider_idx(p.kind);
                        this.luna_ui.settings_model = p.model.clone();
                        this.luna_ui.settings_base_url = p.base_url().to_string();
                        this.luna_ui.settings_api_key_env = p
                            .api_key_env
                            .unwrap_or_else(|| p.kind.env_var().to_string());
                        mut_cx.notify();
                    }),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(if streaming {
                            "streaming"
                        } else {
                            profile.kind.label()
                        }),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.accent))
                        .child(profile.model.clone()),
                ),
        )
        .child(
            // Token counter (rough estimate: ~4 chars per token).
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(format!("≈{tokens} tok")),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .child(plus_icon(14.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child("New chat"),
                )
                .cursor_pointer()
                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                .rounded_none()
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.luna.session = ChatSession::new(
                            this.luna
                                .config
                                .profile()
                                .map(|p| p.kind.label())
                                .unwrap_or("OpenAI Compatible"),
                            this.luna
                                .config
                                .profile()
                                .map(|p| p.model.clone())
                                .unwrap_or_default(),
                        );
                        cx.notify();
                    }),
                ),
        )
        .child(
            // Controlled vs Direct Chat mode toggle.
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .cursor_pointer()
                .rounded_none()
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .text_size(px(10.0))
                .text_color(if view.luna.luna_mode == LunaMode::Controlled {
                    gpui::rgb(theme.accent_fg())
                } else {
                    gpui::rgb(theme.fg_secondary)
                })
                .bg(if view.luna.luna_mode == LunaMode::Controlled {
                    gpui::Background::from(gpui::rgb(theme.accent))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(if view.luna.luna_mode == LunaMode::Controlled {
                    "Controlled"
                } else {
                    "Direct Chat"
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        let new_mode = if this.luna.luna_mode == LunaMode::Controlled {
                            LunaMode::DirectChat
                        } else {
                            LunaMode::Controlled
                        };
                        this.luna.set_mode(new_mode);
                        mut_cx.notify();
                    }),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .child(settings_icon(14.0, theme.fg_muted))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child("Settings"),
                )
                .cursor_pointer()
                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                .rounded_none()
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.luna_ui.settings_open = true;
                        this.luna_ui.settings_focus = 0;
                        let p = this.luna.config.profile().cloned().unwrap_or_default();
                        this.luna_ui.settings_provider_idx = provider_idx(p.kind);
                        this.luna_ui.settings_model = p.model.clone();
                        this.luna_ui.settings_base_url = p.base_url().to_string();
                        this.luna_ui.settings_api_key_env = p
                            .api_key_env
                            .unwrap_or_else(|| p.kind.env_var().to_string());
                        mut_cx.notify();
                    }),
                ),
        )
        .child(
            div()
                .w(px(32.0))
                .h(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .rounded_none()
                .child(close_icon(14.0))
                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.luna_ui.luna_open = false;
                        cx.notify();
                    }),
                ),
        )
}

/// Map a `ProviderKind` to the settings provider index.
pub(crate) fn provider_idx(kind: ProviderKind) -> usize {
    match kind {
        ProviderKind::OpenAiCompat => 0,
        ProviderKind::Anthropic => 1,
        ProviderKind::Gemini => 2,
        ProviderKind::Ollama => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_idx_covers_all_kinds() {
        assert_eq!(provider_idx(ProviderKind::OpenAiCompat), 0);
        assert_eq!(provider_idx(ProviderKind::Anthropic), 1);
        assert_eq!(provider_idx(ProviderKind::Gemini), 2);
        assert_eq!(provider_idx(ProviderKind::Ollama), 3);
    }
}
