//! Status renders and the approve/reject bar for the Luna plan tab.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    luna::composer_input::send_luna_message, luna::dock_tabs::LunaTab, theme::Theme, tokens::*,
    view::EditorView,
};
use meow_engine::luna::{AgentPhase, ControlMachine, LunaMode};

/// No plan defined yet.
pub(crate) fn render_no_plan(theme: &Theme) -> Div {
    div()
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .child("No plan defined. Ask luna to plan a task first.")
}

/// Waiting on clarifying questions.
pub(crate) fn render_awaiting_questions(theme: &Theme) -> Div {
    div()
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .child("Waiting for clarifying questions to be answered.")
}

/// Plan blocked state.
pub(crate) fn render_blocked(theme: &Theme, _control: &ControlMachine) -> Div {
    div()
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.error))
        .child("Plan blocked — see watchdog banner above.")
}

/// All plan nodes verified: done.
pub(crate) fn render_done(theme: &Theme) -> Div {
    div()
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.success))
        .child("All plan nodes verified. Task complete.")
}

/// Global approve/reject bar shown while awaiting approval.
pub(crate) fn approval_bar(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &EditorView,
    control: &ControlMachine,
) -> Div {
    if control.phase != AgentPhase::AwaitingApproval {
        return div();
    }
    let can_approve = !control.has_unanswered_required();
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child(
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(if can_approve {
                    "All questions answered. "
                } else {
                    "Answer required questions first. "
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .cursor_pointer()
                .rounded_none()
                .px(px(SPACE_MD))
                .py(px(SPACE_XS))
                .text_size(px(12.0))
                .text_color(if can_approve {
                    gpui::rgb(theme.accent_fg())
                } else {
                    gpui::rgb(theme.fg_muted)
                })
                .bg(if can_approve {
                    gpui::Background::from(gpui::rgb(theme.accent))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child("Approve & run plan")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        if can_approve {
                            if this.luna.control.approve_plan().is_ok() {
                                // Seed the coordinator and assign the first
                                // ready worker, then launch a live
                                // AgentLoopRunner turn for the assigned node.
                                if let Some(plan) = &this.luna.control.plan {
                                    let _ = this.luna_coordinator.seed_from_plan(plan);
                                    let _ = this.luna_coordinator.assign_next(plan);
                                    if let Some(node) = plan
                                        .nodes
                                        .iter()
                                        .find(|n| n.depends_on.is_empty())
                                        .cloned()
                                    {
                                        let allowed = if node.allowed_paths.is_empty() {
                                            "<none>".to_string()
                                        } else {
                                            node.allowed_paths.join(", ")
                                        };
                                        let mut prompt = format!(
                                            "Goal: {}\n\nActive Node: {} — {}\n\nAllowed paths: {}\nOnly modify files within allowed_paths.",
                                            plan.goal, node.id, node.title, allowed
                                        );
                                        if let Some(cmd) = &node.verification_cmd {
                                            prompt.push_str(&format!(
                                                "\n\nVerification command: {cmd}"
                                            ));
                                        }
                                        this.luna_ui.tab = LunaTab::Chat;
                                        this.luna.luna_mode = LunaMode::Controlled;
                                        this.luna_ui.chat_input = prompt;
                                        send_luna_message(this, mut_cx);
                                    }
                                }
                            }
                            mut_cx.notify();
                        }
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
                .px(px(SPACE_MD))
                .py(px(SPACE_XS))
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child("Reject")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.luna.control.block("plan rejected by user");
                        mut_cx.notify();
                    }),
                ),
        )
}
