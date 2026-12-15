use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};

use crate::icons::file_icon;
use crate::theme::Theme;

/// Slim breadcrumb bar (24px) showing the relative path from workspace root.
/// Hidden entirely when there is no active file buffer (Home Screen, scratch,
/// Tutor) — no more stray "No workspace" strip.
pub fn render_breadcrumb(workspace: &meow_engine::workspace::Workspace, theme: &Theme) -> Div {
    let root_dir = workspace.root_dir.as_deref();
    let active_path = workspace.active_buffer().and_then(|b| b.path.as_deref());

    // Hide entirely on Home Screen / scratch / Tutor buffers with no file path.
    let Some(active_path) = active_path else {
        return div();
    };
    let Some(root_dir) = root_dir else {
        return div();
    };

    let Ok(relative) = active_path.strip_prefix(root_dir) else {
        return div();
    };

    let display: String = relative
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect::<Vec<_>>()
        .join(" › ");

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
        .child(file_icon(active_path, 13.0))
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_primary))
                .font_weight(FontWeight::MEDIUM)
                .child(if display.is_empty() {
                    active_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string()
                } else {
                    display
                }),
        )
        .child(div().flex_1())
        .flex_shrink_0()
}
