//! Luna dock footer: provider/model badge (quick model switcher), Local-Only
//! lock, secrets-redacted warning, and token count.
//!
//! Sharp `0px` grid throughout.

use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_core::list_nav::move_selection_wrap;

/// Telemetry footer: clickable provider/model badge (quick model switcher),
/// Local-Only lock, secrets-redacted warning, and token count.
///
/// Clicking the provider/model badge cycles through the configured BYOK
/// profiles and persists the selection to `~/.config/meow/luna.toml`.
pub(crate) fn render_luna_footer(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    let profile = view.luna.config.profile().cloned().unwrap_or_default();
    let tokens = view.luna.effective_total_tokens();
    let local_only = view.luna.config.is_local_only();
    let names: Vec<String> = view.luna.config.profiles.keys().cloned().collect();
    let redacted = view.luna.secrets_redacted;

    let mut badge = div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .px(px(SPACE_XS))
        .py(px(0.0))
        .bg(Background::from(gpui::rgb(theme.bg_hover)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .child(profile.kind.label())
        .child("/")
        .child(profile.model.clone())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                let current = this.luna.config.active.clone().unwrap_or_default();
                let next_idx = names
                    .iter()
                    .position(|n| n == &current)
                    .map(|i| move_selection_wrap(i, names.len(), 1))
                    .unwrap_or(0);
                let next = names[next_idx].clone();
                this.luna.config.active = Some(next.clone());
                let _ = this.luna.config.save();
                mut_cx.notify();
                this.session
                    .workspace
                    .set_status(format!("Model switched to {next}"));
            }),
        );

    if redacted > 0 {
        badge = badge.child(format!(" · {redacted} redacted"));
    }

    div()
        .h(px(22.0))
        .flex_shrink_0()
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .flex()
        .items_center()
        .gap(px(SPACE_SM))
        .px(px(SPACE_SM))
        .text_size(px(TEXT_MICRO))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(badge)
        .when(local_only, |this| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_XS))
                    .px(px(SPACE_XS))
                    .py(px(0.0))
                    .rounded_none()
                    .bg(Background::from(gpui::rgb(theme.bg_hover)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .child("LOCAL ONLY"),
            )
        })
        .when(redacted > 0, |this| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_XS))
                    .px(px(SPACE_XS))
                    .py(px(0.0))
                    .rounded_none()
                    .bg(Background::from(gpui::rgb(theme.warning)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(format!("{redacted} secrets redacted")),
            )
        })
        .child(div().flex_1())
        .child(format!("{tokens} tokens"))
}
