//! Explorer inline-prompt rendering for the sidebar.
//!
//! Extracted from `sidebar.rs` to keep that module under the 300 LOC cap.
//! Renders a sharp 0px prompt strip directly below the PROJECT header when an
//! explorer inline-prompt (new file / rename / delete) is open.

use crate::theme::Theme;
use crate::view::EditorView;
use gpui::{Background, Div, InteractiveElement, ParentElement, Styled, div, px};
use meow_engine::explorer::FileExplorer;

/// Render the explorer inline-prompt strip directly below the sidebar header.
///
/// Shows the action label (`New file:`, `Rename:`, `Delete? (y/n)`), a muted
/// hint (`Enter create · Esc cancel`, etc.), the current input buffer, and a
/// clickable × cancel button. The whole strip uses `theme.bg_panel` with an
/// accent left border so the active prompt is unmistakable.
pub(crate) fn render_explorer_prompt(
    explorer: &FileExplorer,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let Some(prompt) = &explorer.prompt else {
        return div();
    };
    let label = match prompt.action {
        meow_engine::explorer::ExplorerAction::Create => "New file:",
        meow_engine::explorer::ExplorerAction::Rename => "Rename:",
        meow_engine::explorer::ExplorerAction::Delete => "Delete? (y/n)",
    };
    let hint = match prompt.action {
        meow_engine::explorer::ExplorerAction::Create => "Enter create · Esc cancel",
        meow_engine::explorer::ExplorerAction::Rename => "Enter rename · Esc cancel",
        meow_engine::explorer::ExplorerAction::Delete => "y confirm · n cancel",
    };

    // Build the × cancel button separately so `interactivity()` can be applied
    // without returning `()` from the method chain.
    let mut cancel_btn = div()
        .w(px(16.0))
        .h(px(16.0))
        .flex_shrink_0()
        .rounded_none()
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::transparent_black())
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted))
        .child("×");
    cancel_btn
        .interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.dismiss_explorer_prompt(cx);
            cx.stop_propagation();
        }));

    div()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .rounded_none()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_b_1()
        .border_l_2()
        .border_color(gpui::rgb(theme.accent))
        .flex()
        .flex_col()
        .gap(px(3.0))
        .px(px(8.0))
        .py(px(4.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(gpui::rgb(theme.prompt_label))
                        .font_weight(gpui::FontWeight::BOLD)
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(hint),
                )
                .child(cancel_btn),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .text_color(gpui::rgb(theme.prompt_input))
                        .child(prompt.buf.clone()),
                )
                .child(
                    div()
                        .w(px(2.0))
                        .h(px(14.0))
                        .flex_shrink_0()
                        .rounded_none()
                        .bg(Background::from(gpui::rgb(theme.accent))),
                ),
        )
}
