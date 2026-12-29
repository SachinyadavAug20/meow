//! Right-side Luna dock panel (`Ctrl+L` / activity-rail icon).
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`). Mirrors meow's
//! exact design language: Midnight `#171B24` surfaces, Mint `#A6F0C6` accent,
//! Off-white `#F1F4F8` foreground, Slate `#929BAA` muted, 1px `border_subtle`,
//! zero-radius panels, 4px spacing grid.

use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Div, InteractiveElement, MouseButton, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

use crate::{
    luna::{
        agents_panel::render_luna_agents, diff_review::render_pending_diff_card,
        dock_header::render_luna_header, dock_modified::render_modified_session_files,
        dock_plan::render_luna_plan, dock_questions::render_luna_questions,
        dock_stream::render_luna_stream, dock_tabs::LunaTab, history_drawer::render_history_drawer,
        human_panel::render_human_panel, media_panel::render_media_panel,
        mention_picker::render_mention_picker, settings_panel::render_settings_panel,
        skills_panel::render_skills_panel,
    },
    theme::Theme,
    tokens::*,
    view::EditorView,
};
use meow_core::luna::ContextPillKind;

/// Toggle the Luna dock open/closed.
pub(crate) fn toggle_luna(view: &mut EditorView) {
    view.luna_ui.luna_open = !view.luna_ui.luna_open;
    if view.luna_ui.luna_open {
        view.focus_luna_pane();
    } else {
        view.focus_editor_pane();
    }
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
    let luna_focused = view.luna_has_focus();

    div()
        .flex_1()
        .min_w(px(360.0))
        .child(render_luna_focus_bar(luna_focused, theme))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col()
        .min_h_0()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                // Clicking anywhere in the Luna dock focuses the composer so
                // keystrokes go into Luna, not the code editor.
                if !this.luna_has_focus() {
                    this.focus_luna_pane();
                    this.reset_composer_blink(mut_cx);
                    mut_cx.notify();
                }
            }),
        )
        .child(render_luna_header(cx, theme, view))
        .child(crate::luna::dock_tab_bar::render_luna_tab_bar(
            cx, theme, view,
        ))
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
            div()
                .id(("history-drawer-wrapper", 0usize))
                .child(render_history_drawer(view, cx, theme))
        } else {
            match view.luna_ui.tab {
                // Chat keeps its own scroll container (`#luna-chat-scroll`) so
                // the smart auto-scroll / pinned-to-bottom tracking works.
                LunaTab::Chat => div()
                    .id(("luna-chat-wrapper", 0usize))
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(render_luna_questions(view, cx, theme))
                    .child(render_luna_stream(
                        view,
                        cx,
                        theme,
                        streaming,
                        is_configured,
                        view.luna.control.phase,
                    ))
                    // Dismissible error banner: API failures (401, 429,
                    // 400, network) surface here with Retry / Settings / ×.
                    .child(crate::luna::dock_error_banner::render_luna_error_banner(
                        view, cx, theme,
                    ))
                    // `@`-file mention picker: renders as a flex child directly
                    // above the composer card (never overlapping the composer
                    // or Send button). Empty when closed.
                    .child(render_mention_picker(view, cx, theme))
                    // Context chips: exactly what will be sent to the provider,
                    // each with a removable `×`. Enterprise context visibility.
                    .child(render_context_chips(cx, view, theme))
                    .child(crate::luna::composer::render_luna_composer(view, cx, theme)),
                // All other tabs scroll independently so tall content never
                // overflows the dock.
                _ => div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .id(("luna-tab-scroll", 0usize))
                    .overflow_y_scroll()
                    .child(match view.luna_ui.tab {
                        LunaTab::Plan => render_luna_plan(view, cx, theme),
                        LunaTab::Agents => render_luna_agents(view, cx, theme),
                        LunaTab::Skills => render_skills_panel(view, cx, theme),
                        LunaTab::Human => render_human_panel(view, cx, theme),
                        LunaTab::Media => render_media_panel(view, cx, theme),
                        LunaTab::Chat => div(), // unreachable; Chat handled above
                    }),
            }
        })
        .child(render_modified_session_files(cx, view, theme))
        .child(render_settings_panel(view, cx, theme))
        // Telemetry footer: provider + model + Local-Only lock + token count.
        .child(render_luna_footer(view, theme))
}

/// 2px top focus bar for the Luna dock: accent when focused, border_subtle otherwise.
fn render_luna_focus_bar(focused: bool, theme: &Theme) -> Div {
    div().h(px(2.0)).flex_shrink_0().bg(if focused {
        gpui::Background::from(gpui::rgb(theme.accent))
    } else {
        gpui::Background::from(gpui::rgb(theme.border_subtle))
    })
}

/// Context chips above the composer: each context pill with a removable `×`.
/// Gives enterprise users 100% visibility into outbound context before send.
fn render_context_chips(
    cx: &mut gpui::Context<EditorView>,
    view: &EditorView,
    theme: &Theme,
) -> Div {
    if view.luna_ui.context.is_empty() {
        return div();
    }
    let chips: Vec<Div> = view
        .luna_ui
        .context
        .iter()
        .enumerate()
        .map(|(i, pill)| {
            let label = match pill.kind {
                ContextPillKind::File => format!("File: {}", pill.path),
                ContextPillKind::Sel => match pill.line_range {
                    Some((s, e)) => format!("Selection: {} L{}-{}", pill.path, s, e),
                    None => format!("Selection: {}", pill.path),
                },
                ContextPillKind::Diag => format!("Diagnostics: {}", pill.path),
                ContextPillKind::Sym => format!("Symbol: {}", pill.path),
            };
            div()
                .h(px(20.0))
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .rounded_none()
                .bg(Background::from(gpui::rgb(theme.bg_hover)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(label)
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .rounded_none()
                        .child("×")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                mut_cx.stop_propagation();
                                this.luna_ui.context.remove(i);
                                mut_cx.notify();
                            }),
                        ),
                )
        })
        .collect();
    div()
        .flex()
        .flex_row()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .children(chips)
}

/// Telemetry footer: provider + model badge, Local-Only lock, token count.
fn render_luna_footer(view: &EditorView, theme: &Theme) -> Div {
    let profile = view.luna.config.profile().cloned().unwrap_or_default();
    let tokens = view.luna.effective_total_tokens();
    let local_only = view.luna.config.is_local_only();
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
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(profile.kind.label())
                .child("/")
                .child(profile.model.clone()),
        )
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
        .child(div().flex_1())
        .child(format!("{tokens} tokens"))
}
