//! Human tab panel: indexed Obsidian voice skill + editable GitHub PR reply
//! draft.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).
//! Mirrors meow's design language: `theme.fg_primary` on labels/body text,
//! `theme.accent_fg()` on primary buttons, `1px theme.border_strong`
//! dividers.

use gpui::{Div, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};

/// Render the Human tab content.
pub(crate) fn render_human_panel(
    view: &mut EditorView,
    _cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("Human"),
        )
        .child(render_indexed_skill(theme))
        .child(render_divider(theme))
        .child(render_pr_reply_draft(view, theme))
}

/// `1px theme.border_strong` divider between panel sections.
fn render_divider(theme: &Theme) -> Div {
    div()
        .h(px(1.0))
        .w_full()
        .bg(gpui::Background::from(gpui::rgb(theme.border_strong)))
}

/// Indexed Obsidian voice skill card.
fn render_indexed_skill(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .child("Indexed skills")
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(9.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Obsidian · voice"),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .child(
                    div()
                        .rounded_none()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.accent_fg()))
                        .child("voice-skill"),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(10.5))
                        .text_color(gpui::rgb(theme.foreground))
                        .child("Indexed Obsidian voice skill — voice commands mapped to Luna actions; ready for Prompt Proxy injection."),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(9.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("workspace"),
                ),
        )
}

/// Editable GitHub PR reply draft card.
fn render_pr_reply_draft(view: &mut EditorView, theme: &Theme) -> Div {
    let draft = if view.luna_human_pr_draft.is_empty() {
        "Thanks for the review! I’ve addressed the inline comments and added a CHANGELOG entry. The capture controls now emit PR-ready Markdown via Luna’s Visual Workflow Capture tool.\n\ncc @reviewer".to_string()
    } else {
        view.luna_human_pr_draft.clone()
    };
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .child("GitHub PR reply draft")
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.accent_fg()))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .child("Edit"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_strong))
                .rounded_none()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(draft),
        )
}
