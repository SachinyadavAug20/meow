//! Luna dock header: title, mode pill, model badge, token counter, New /
//! Settings / Close icon buttons — all on the sharp `0px` grid.

use gpui::{Background, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    icons::{cat_paw_icon, close_icon, plus_icon, settings_icon},
    theme::Theme,
    tokens::*,
    view::EditorView,
};
use meow_engine::luna::{LunaMode, ProviderKind};

/// Header: two rows, `justify_between`, never clipped.
///
/// Row 1 (34px): Left = cat icon + `luna` + `[Controlled | Chat]` segmented
/// pill. Right = `+` New, `⚙` Settings, `×` Close icon buttons — guaranteed
/// 100% visible, never clipped.
///
/// Row 2 (26px): Left = active model badge (truncated cleanly). Right =
/// `≈{tokens} tok` + `History` button.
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
        .flex_col()
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .rounded_none()
        // --- Row 1: title + mode pill | icon buttons (34px) ---------------
        .child(
            div()
                .h(px(HEADER_ROW_H))
                .flex()
                .items_center()
                .justify_between()
                .px(px(SPACE_LG))
                .child(
                    // Left: icon + title + mode pill.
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
                        )
                        .child(render_mode_pill(cx, theme, view)),
                )
                .child(
                    // Right: icon buttons — always visible, never clipped.
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .child(
                            div()
                                .w(px(32.0))
                                .h(px(32.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .rounded_none()
                                .child(plus_icon(14.0))
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        this.luna.start_new_session();
                                        this.luna_ui.history_open = false;
                                        this.luna_ui.chat_input.clear();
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
                                .child(settings_icon(14.0, theme.fg_secondary))
                                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        this.luna_ui.settings_open = true;
                                        this.luna_ui.settings_focus = 0;
                                        let p =
                                            this.luna.config.profile().cloned().unwrap_or_default();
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
                        ),
                ),
        )
        // --- Row 2: model badge | token counter + History (26px) ----------
        .child(
            div()
                .h(px(26.0))
                .flex()
                .items_center()
                .justify_between()
                .px(px(SPACE_LG))
                .child(
                    // Left: active model badge, truncated cleanly.
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .min_w_0()
                        .overflow_hidden()
                        .px(px(SPACE_SM))
                        .py(px(SPACE_XS))
                        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded_none()
                        .text_size(px(TEXT_MICRO))
                        .text_color(if streaming {
                            gpui::rgb(theme.accent)
                        } else {
                            gpui::rgb(theme.fg_secondary)
                        })
                        .child(profile.model.clone()),
                )
                .child(
                    // Right: token counter + History button.
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(SPACE_XS))
                                .px(px(SPACE_SM))
                                .py(px(SPACE_XS))
                                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                                .border_1()
                                .border_color(gpui::rgb(theme.border_subtle))
                                .rounded_none()
                                .text_size(px(TEXT_MICRO))
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .child(format!("≈{tokens} tok")),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .px(px(8.0))
                                .py(px(2.0))
                                .flex_shrink_0()
                                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                                .border_1()
                                .border_color(if view.luna_ui.history_open {
                                    gpui::rgb(theme.border_active)
                                } else {
                                    gpui::rgb(theme.border_subtle)
                                })
                                .rounded_none()
                                .text_size(px(TEXT_MICRO))
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .cursor_pointer()
                                .child("History")
                                .whitespace_nowrap()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        this.luna_ui.history_open = !this.luna_ui.history_open;
                                        if this.luna_ui.history_open {
                                            this.luna_ui.saved_sessions =
                                                this.luna.list_saved_sessions();
                                        }
                                        mut_cx.notify();
                                    }),
                                ),
                        ),
                ),
        )
}

/// `Controlled | Chat` segmented mode pill.
fn render_mode_pill(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &mut EditorView,
) -> Div {
    let controlled = view.luna.luna_mode == LunaMode::Controlled;
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .px(px(SPACE_XS))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_MICRO))
        .text_color(if controlled {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if controlled {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(if controlled {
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
        )
}

/// Map a `ProviderKind` to the settings provider index.
pub(crate) fn provider_idx(kind: ProviderKind) -> usize {
    match kind {
        ProviderKind::OpenAiCompat => 0,
        ProviderKind::Anthropic => 1,
        ProviderKind::Gemini => 2,
        ProviderKind::Ollama => 3,
        ProviderKind::Nvidia => 4,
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
        assert_eq!(provider_idx(ProviderKind::Nvidia), 4);
    }
}
