//! Agents tab panel for the Luna dock.
//!
//! Renders active worker cards (role badge, plan node, owned paths, live file
//! locks, token count, Pause/Abort controls) and a live Lock Table strip
//! showing currently locked files and the agent holding each lease. Also
//! exposes a Max Parallel Agents toggle (1-4) so the user controls RAM/CPU
//! concurrency directly.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};

/// Render the Agents tab content.
pub(crate) fn render_luna_agents(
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
                .child("Multi-Agent Orchestration"),
        )
        .child(super::agents_panel_max_parallel::render_max_parallel(
            cx, theme, view,
        ))
        .child(super::agents_panel_workers::render_worker_cards(
            cx, theme, view,
        ))
        .child(super::agents_panel_lock_table::render_lock_table(
            cx, theme, view,
        ))
}
