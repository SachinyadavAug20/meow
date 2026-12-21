//! Plan DAG node rendering for the Luna plan tab.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{ControlMachine, NodeStatus, PlanNode};

/// Render plan DAG nodes with status badges and allowed-path scopes.
pub(crate) fn render_plan_nodes(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &EditorView,
    control: &ControlMachine,
) -> Div {
    let plan = match &control.plan {
        Some(p) => p,
        None => return crate::luna::dock_plan_status::render_no_plan(theme),
    };

    div().flex().flex_col().gap(px(SPACE_MD)).children(
        plan.nodes
            .iter()
            .map(|node| render_plan_node(cx, theme, view, control, node)),
    )
}

/// One plan node row.
fn render_plan_node(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &EditorView,
    control: &ControlMachine,
    node: &PlanNode,
) -> Div {
    let status_color = match node.status {
        NodeStatus::Pending => theme.fg_muted,
        NodeStatus::Approved => theme.accent,
        NodeStatus::Running => theme.fg_primary,
        NodeStatus::Pass => theme.success,
        NodeStatus::Blocked | NodeStatus::Failed => theme.error,
    };

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_MD))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_SM))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(theme.foreground))
                        .child(node.title.clone()),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(status_color))
                        .child(node_status_label(node.status)),
                ),
        )
        .child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(format!("Scope: {}", node.allowed_paths.join(", "))),
        )
        .child(if node.status == NodeStatus::Pending {
            render_node_buttons(cx, theme, _view, control, node)
        } else {
            div()
        })
}

/// Status label text.
fn node_status_label(status: NodeStatus) -> &'static str {
    match status {
        NodeStatus::Pending => "PENDING",
        NodeStatus::Approved => "APPROVED",
        NodeStatus::Running => "RUNNING",
        NodeStatus::Pass => "PASS",
        NodeStatus::Blocked => "BLOCKED",
        NodeStatus::Failed => "FAILED",
    }
}

/// Approve & Run / Reject buttons for a pending node.
fn render_node_buttons(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &EditorView,
    control: &ControlMachine,
    node: &PlanNode,
) -> Div {
    // Clone into owned values so the click listener can outlive this call.
    let node_id = node.id.clone();
    let can_run = !control.has_unanswered_required();
    div()
        .flex()
        .gap(px(SPACE_XS))
        .pt(px(SPACE_XS))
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
                .text_color(if can_run {
                    gpui::rgb(theme.accent_fg())
                } else {
                    gpui::rgb(theme.fg_muted)
                })
                .bg(if can_run {
                    gpui::Background::from(gpui::rgb(theme.accent))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child("Approve & run")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        if can_run {
                            // Approve the plan and start executing this node.
                            let _ = this.luna.control.approve_plan();
                            let _ = this.luna.control.start_execution(&node_id);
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
