use gpui::{Background, Context, Div, InteractiveElement, ParentElement, Styled, div, px};
use meow_core::PreviewMode;

use crate::{theme::Theme, view::EditorView};

/// A small clickable icon button used in the preview toolbar.
pub(crate) fn icon_button<F>(
    _view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    label: &str,
    on_click: F,
) -> Div
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    let label = label.to_string();
    let mut btn = div()
        .w(px(22.0))
        .h(px(22.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(gpui::px(4.0))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_primary))
        .cursor_pointer()
        .child(label.clone())
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    btn.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            on_click(this, cx);
            cx.stop_propagation();
            cx.notify();
        }));
    btn
}

/// A pill-shaped toggle button used in the preview toolbar.
pub(crate) fn pill_button<F>(
    _view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    label: &str,
    _active: bool,
    on_click: F,
) -> Div
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    let label = label.to_string();
    let mut btn = div()
        .px(px(8.0))
        .py(px(5.0))
        .rounded(gpui::px(6.0))
        .text_xs()
        .cursor_pointer()
        .child(label.clone())
        .text_color(gpui::rgb(theme.fg_secondary))
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    btn.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            on_click(this, cx);
            cx.stop_propagation();
            cx.notify();
        }));
    btn
}

/// Format a byte count into a human-readable size (e.g. `142 KB`).
pub(crate) fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut idx = 0;
    while size >= 1024.0 && idx < UNITS.len() - 1 {
        size /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", size as u64, UNITS[idx])
    } else {
        format!("{:.1} {}", size, UNITS[idx])
    }
}

/// Whether the given preview mode shows the rendered (non-code) view.
pub(crate) fn show_preview(mode: PreviewMode) -> bool {
    mode == PreviewMode::Preview || mode == PreviewMode::Split
}
