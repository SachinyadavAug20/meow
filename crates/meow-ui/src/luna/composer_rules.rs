//! Rules badge rendering for the Luna composer toolbar.
//!
//! Renders a clickable "Rules: {rel}" micro-badge next to the + File / + Sel /
//! + Diag buttons, opening the project rules file on click.

use crate::view::EditorView;
use gpui::{Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

/// Render the clickable "Rules: {rel}" badge next to the context toolbar
/// buttons. Returns an empty `div()` when no rules source is configured.
pub(crate) fn render_rules_badge(
    view: &EditorView,
    cx: &mut Context<EditorView>,
    theme: &crate::theme::Theme,
) -> Div {
    let Some(rel) = &view.luna_ui.rules_source else {
        return div();
    };
    let label = format!("Rules: {rel}");
    let root = view.session.workspace.root_dir.clone();
    let path = root.as_ref().map(|r| r.join(rel));
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(8.0))
        .py(px(2.0))
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .child(label)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                let Some(path) = path.clone() else {
                    return;
                };
                this.open_file(path, mut_cx);
                mut_cx.notify();
            }),
        )
}
