//! Human tab panel: voice profile + reply drafter for the "Human" Voice
//! Engine. Learns personal writing style from notes/PRs and drafts replies
//! in the user's authentic voice — always editable before copy/send.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).
//! Mirrors meow's design language: `theme.fg_primary` on labels/body text,
//! `theme.accent_fg()` on primary buttons, `1px theme.border_strong`
//! dividers.

use crate::luna::reply_drafter_ui::render_reply_drafter;
use crate::luna::voice_profile::{render_divider, render_voice_profile};
use crate::{theme::Theme, tokens::*, view::EditorView};
use gpui::{Div, ParentElement, Styled, div, px};

/// Render the Human tab content.
pub(crate) fn render_human_panel(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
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
        .child(render_voice_profile(view, cx, theme))
        .child(render_divider(theme))
        .child(render_reply_drafter(view, cx, theme))
}
