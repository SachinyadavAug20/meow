//! Agents tab panel - worker cards.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{AgentId, AgentRole, WorkerStatus};

/// Active worker cards.
pub(crate) fn render_worker_cards(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &mut EditorView,
) -> Div {
    div().flex().flex_col().gap(px(SPACE_SM)).children(
        (1..=view.luna_ui.max_parallel.clamp(1, 4))
            .map(|lane| render_worker_card(cx, theme, view, lane as AgentId)),
    )
}

/// One worker card.
fn render_worker_card(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &mut EditorView,
    lane: AgentId,
) -> Div {
    let state = view.luna_coordinator.worker_state(lane);
    let running = state.is_some_and(|s| s.status == WorkerStatus::Running);
    let role = state.map_or(AgentRole::Ui, |s| s.role);
    let node_id = state.map_or(String::new(), |s| s.node_id.clone());

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_MD))
        .bg(if running {
            gpui::Background::from(gpui::rgb(theme.bg_selection))
        } else {
            gpui::Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(if running {
            gpui::rgb(theme.border_active)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .rounded_none()
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .gap(px(SPACE_XS))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .child(
                            div()
                                .w(px(16.0))
                                .h(px(16.0))
                                .rounded_none()
                                .bg(gpui::Background::from(gpui::rgb(role.chip_color())))
                                .text_size(px(10.0))
                                .text_color(gpui::rgb(theme.accent_fg()))
                                .child(role.label()),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(gpui::rgb(theme.foreground))
                                .child(format!("Worker {lane}")),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(if running {
                            gpui::rgb(theme.success)
                        } else {
                            gpui::rgb(theme.fg_muted)
                        })
                        .child(if running {
                            format!("Running: {node_id}")
                        } else {
                            "Idle".to_string()
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child("Paths:")
                .child(div().text_size(px(10.0)).child(match state {
                    Some(s) if !s.allowed_paths.is_empty() => s.allowed_paths.join(", "),
                    _ => "-".to_string(),
                })),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_SM))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.foreground))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .child(if running { "Pause" } else { "Resume" })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                if running {
                                    this.luna_coordinator.pause_worker(lane);
                                } else {
                                    this.luna_coordinator.resume_worker(lane);
                                }
                                mut_cx.notify();
                            }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.error))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .child("Abort")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                this.luna_coordinator.abort_worker(lane);
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
}
