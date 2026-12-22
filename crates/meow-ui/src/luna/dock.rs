//! Right-side Luna dock panel (`Ctrl+L` / activity-rail icon).
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`). Mirrors meow's
//! exact design language: Midnight `#171B24` surfaces, Mint `#A6F0C6` accent,
//! Off-white `#F1F4F8` foreground, Slate `#929BAA` muted, 1px `border_subtle`,
//! zero-radius panels, 4px spacing grid.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    luna::{
        agents_panel::render_luna_agents, diff_review::render_pending_diff_card,
        dock_header::render_luna_header, dock_plan::render_luna_plan,
        dock_questions::render_luna_questions, dock_stream::render_luna_stream, dock_tabs::LunaTab,
        history_drawer::render_history_drawer, human_panel::render_human_panel,
        media_panel::render_media_panel, proxy_panel::render_proxy_bar,
        settings_panel::render_settings_panel, skills_panel::render_skills_panel,
    },
    theme::Theme,
    tokens::*,
    view::EditorView,
};
use meow_engine::luna::{ChunkKind, HybridIndex, Role, chunk, embed, ingest_folder};
use std::path::{Path, PathBuf};

/// Toggle the Luna dock open/closed.
pub(crate) fn toggle_luna(view: &mut EditorView) {
    view.luna_ui.luna_open = !view.luna_ui.luna_open;
}

/// Render the Luna dock panel. Returns an empty div when closed.
pub(crate) fn render_luna_dock(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.luna_ui.luna_open {
        return div();
    }

    let streaming = view.luna.streaming;
    let is_configured = view.luna.is_configured();

    // Rough token estimate: ~4 chars per token across assistant messages.
    let total_chars: usize = view
        .luna
        .session
        .messages
        .iter()
        .filter(|m| m.role == Role::Assistant)
        .map(|m| m.text_concat().len())
        .sum::<usize>();
    let tokens = total_chars / 4;

    div()
        .w(px(420.0))
        .h_full()
        .flex_shrink_0()
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col()
        .min_h_0()
        .child(render_luna_header(
            cx,
            theme,
            streaming,
            tokens as u32,
            view,
        ))
        .child(render_luna_tab_bar(cx, theme, view))
        // Pending diff card: show whichever is active — the live loop's
        // `view.luna.pending_diff` or the standalone/QA `view.luna_ui.pending_diff`.
        .child(
            if let Some(diff) = view
                .luna
                .pending_diff
                .as_ref()
                .or(view.luna_ui.pending_diff.as_ref())
            {
                let diff_clone = diff.clone();
                render_pending_diff_card(cx, view, theme, &diff_clone)
            } else {
                div()
            },
        )
        // Tab content + composer: fills remaining height. When the history
        // drawer is open it replaces the tab content.
        .child(if view.luna_ui.history_open {
            render_history_drawer(view, cx, theme)
        } else {
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(match view.luna_ui.tab {
                    LunaTab::Chat => div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .child(render_luna_questions(view, cx, theme))
                        .child(render_luna_stream(
                            view,
                            cx,
                            theme,
                            streaming,
                            is_configured,
                            view.luna.control.phase,
                        ))
                        .child(render_proxy_bar(view, cx, theme))
                        .child(crate::luna::composer::render_luna_composer(view, cx, theme)),
                    LunaTab::Plan => render_luna_plan(view, cx, theme),
                    LunaTab::Agents => render_luna_agents(view, cx, theme),
                    LunaTab::Skills => render_skills_panel(view, cx, theme),
                    LunaTab::Human => render_human_panel(view, cx, theme),
                    LunaTab::Media => render_media_panel(view, cx, theme),
                })
        })
        .child(render_rag_footer(view, cx, theme))
        .child(render_settings_panel(view, cx, theme))
}

/// Tab bar: compact `0px` buttons with an active `2px` accent bottom stripe.
fn render_luna_tab_bar(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &EditorView,
) -> Div {
    div()
        .flex()
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .children(LunaTab::ALL.into_iter().map(|tab| {
            let active = view.luna_ui.tab == tab;
            div()
                .flex()
                .items_center()
                .px(px(SPACE_MD))
                .py(px(SPACE_SM))
                .text_size(px(12.0))
                .font_weight(if active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(if active {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.fg_secondary)
                })
                .child(tab.label())
                .child(if active {
                    // Active indicator: 2px accent bottom stripe.
                    div()
                        .h(px(ACCENT_STRIPE))
                        .w_full()
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                } else {
                    div()
                })
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.luna_ui.tab = tab;
                        mut_cx.notify();
                    }),
                )
        }))
}

/// Dock footer: RAG chunk count + Re-index button.
fn render_rag_footer(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let count = view.luna_ui.rag_index.len();
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .text_size(px(10.0))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(format!("RAG: {count} chunks indexed"))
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
                .text_color(gpui::rgb(theme.fg_primary))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_strong))
                .child("Re-index")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        // Clear and rebuild the local RAG index from the workspace.
                        this.luna_ui.rag_index = HybridIndex::new();
                        this.luna_ui.rag_chunks.clear();
                        let folder = PathBuf::from(".");
                        let entries = ingest_folder(&folder);
                        for entry in &entries {
                            for c in
                                chunk(Path::new(&entry.path), &entry.content, ChunkKind::Markdown)
                            {
                                let vector = embed(&c.content, 64);
                                this.luna_ui.rag_index.add(&c, Some(vector));
                                this.luna_ui
                                    .rag_chunks
                                    .insert(c.id.clone(), c.content.clone());
                            }
                        }
                        mut_cx.notify();
                    }),
                ),
        )
}
