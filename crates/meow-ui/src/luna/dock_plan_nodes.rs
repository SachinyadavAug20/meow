//! Plan DAG node rendering for the Luna plan tab.

use gpui::{Div, ParentElement, Styled, div, px};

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

/// One plan node row: title flush-left, status pill flush-right.
fn render_plan_node(
    _cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &EditorView,
    _control: &ControlMachine,
    node: &PlanNode,
) -> Div {
    let (pill_bg, pill_text) = match node.status {
        NodeStatus::Pass => (theme.success, theme.accent_fg()),
        NodeStatus::Running => (theme.accent, theme.accent_fg()),
        NodeStatus::Pending => (theme.bg_hover, theme.fg_primary),
        NodeStatus::Blocked | NodeStatus::Failed => (theme.error, theme.accent_fg()),
        NodeStatus::Approved => (theme.accent, theme.accent_fg()),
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
        // Header row: title left, status badge flush-right.
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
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
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .rounded_none()
                        .px(px(6.0))
                        .py(px(2.0))
                        .text_size(px(10.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(pill_text))
                        .bg(gpui::Background::from(gpui::rgb(pill_bg)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .whitespace_nowrap()
                        .child(node_status_label(node.status)),
                ),
        )
        .child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(format!("Scope: {}", node.allowed_paths.join(", "))),
        )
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
