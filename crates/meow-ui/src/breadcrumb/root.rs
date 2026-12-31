use crate::breadcrumb::breadcrumb_pill::render_mode_pill;
use crate::breadcrumb::breadcrumb_segments::render_breadcrumb_segments;
use crate::theme::Theme;
use crate::tokens::BREADCRUMB_H;
use crate::view::EditorView;
use gpui::{Background, Context, Div, ParentElement, Styled, div, px};

/// Slim breadcrumb bar showing the relative path from workspace root.
/// Hidden on Home Screen / scratch / Tutor buffers with no file path.
/// Directory segments are clickable; clicking one opens the Explorer,
/// expands ancestor directories, and selects that folder.
pub fn render_breadcrumb(
    workspace: &meow_engine::workspace::Workspace,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    // Hide entirely on Home Screen / scratch / Tutor buffers with no file path.
    let active_path = workspace.active_buffer().and_then(|b| b.path.as_deref());
    let Some(_) = active_path else {
        return div();
    };

    let (bar, show_preview, mode) = render_breadcrumb_segments(workspace, theme, cx);

    // Preview toggle pill for Markdown / Mermaid / SVG buffers ([Code |
    // Preview | Split]).
    let mode_pill = if show_preview {
        Some(render_mode_pill(cx, theme, mode).flex_shrink_0())
    } else {
        None
    };

    // `justify_between()`: path segments on the left, mode pill on the right.
    // The left path container must not expand past the window width (long
    // paths would clip the right-side pill). The pill is `.flex_shrink_0()`
    // so [Code | Preview | Split] is ALWAYS 100% visible.
    div()
        .h(px(BREADCRUMB_H))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .justify_between()
        .pl(px(12.0))
        .pr(px(12.0))
        .text_size(px(11.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(div().flex_1().min_w_0().overflow_hidden().child(bar))
        .child(mode_pill.unwrap_or_else(|| div()).flex_shrink_0())
}
