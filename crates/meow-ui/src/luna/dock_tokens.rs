//! Token budget pill and Export MD button for the Luna dock header.
//!
//! Extracted from `dock_header.rs` to stay under the 300 LOC cap.

use gpui::{Background, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use meow_engine::luna::LunaEngine;

/// Render the token counter pill with budget-based warning/error coloring.
///
/// When usage >= 75% of budget, the pill highlights in `theme.warning`;
/// >= 90% in `theme.error`.
pub(crate) fn render_token_pill(theme: &Theme, view: &EditorView, profile_model: &str) -> Div {
    let total_tokens = view.luna.effective_total_tokens();
    let budget = LunaEngine::context_budget_tokens(profile_model);
    let pct = if budget > 0 {
        total_tokens as f32 / budget as f32
    } else {
        0.0
    };
    let token_color = if pct >= 0.90 {
        theme.error
    } else if pct >= 0.75 {
        theme.warning
    } else {
        theme.fg_secondary
    };

    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(if pct >= 0.75 {
            gpui::rgb(token_color)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .text_color(gpui::rgb(token_color))
        .child(format!("≈{total_tokens} tok"))
}

/// Render the Export MD button that copies the session as Markdown to the clipboard.
pub(crate) fn render_export_md_button(cx: &mut gpui::Context<EditorView>, theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(8.0))
        .py(px(2.0))
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .text_color(gpui::rgb(theme.fg_primary))
        .cursor_pointer()
        .child("Export MD")
        .whitespace_nowrap()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                let md = this.luna.export_session_markdown();
                mut_cx.write_to_clipboard(gpui::ClipboardItem::new_string(md.clone()));
                this.last_clipboard_write = Some(md);
                this.session
                    .workspace
                    .set_status("Copied chat Markdown to clipboard");
                mut_cx.notify();
            }),
        )
}
