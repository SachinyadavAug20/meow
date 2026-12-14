use gpui::{Background, IntoElement, ParentElement, Styled, div, px};

use crate::icons::file_icon;
use crate::theme::Theme;

/// Slim breadcrumb bar (24px) showing the relative path from workspace root.
/// Always visible, even when Explorer is hidden.
pub fn render_breadcrumb(
    workspace: &meow_engine::workspace::Workspace,
    theme: &Theme,
) -> impl IntoElement {
    let root_dir = workspace.root_dir.as_deref();
    let active_path = workspace.active_buffer().and_then(|b| b.path.as_deref());

    let relative =
        active_path.and_then(|path| root_dir.and_then(|root| path.strip_prefix(root).ok()));

    let display = relative
        .map(|rel| {
            rel.components()
                .filter_map(|c| c.as_os_str().to_str())
                .collect::<Vec<_>>()
                .join(" › ")
        })
        .unwrap_or_else(|| {
            active_path
                .and_then(|p| p.file_name().and_then(|n| n.to_str()))
                .unwrap_or("")
                .to_string()
        });

    let active_path_cloned = active_path.map(|p| p.to_path_buf());

    div()
        .h(px(24.0))
        .bg(Background::from(gpui::rgb(theme.background)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border))
        .flex()
        .items_center()
        .pl(px(10.0))
        .pr(px(6.0))
        .text_xs()
        .text_color(gpui::rgb(theme.gutter_fg))
        .child(if let Some(path) = active_path_cloned.as_deref() {
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(file_icon(path, 13.0))
                .child(if !display.is_empty() {
                    display.clone()
                } else {
                    path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string()
                })
        } else if !display.is_empty() {
            div().child(display.clone())
        } else {
            div().child("No workspace")
        })
        .child(div().flex_1())
}
