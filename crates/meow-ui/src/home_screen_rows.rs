use gpui::{
    Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, Window, div, px,
};
use meow_engine::workspace::Workspace;

use crate::icons::render_file_icon;
use crate::theme::Theme;
use crate::tokens::ICON_MD;
use crate::view::EditorView;

/// A single quick-action row: keycap badge + SVG icon + label, clickable.
pub(super) fn quick_action_row<F>(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    id: &'static str,
    key: &str,
    icon: impl gpui::IntoElement,
    label: &str,
    desc: &str,
    on_activate: F,
) -> gpui::Stateful<Div>
where
    F: Fn(&mut EditorView, &mut gpui::Context<EditorView>) + 'static,
{
    let key_div = div()
        .px(px(5.0))
        .py(px(1.5))
        .bg(gpui::rgb(theme.bg_elevated))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(11.0))
        .text_color(gpui::rgb(theme.accent))
        .font_weight(FontWeight::BOLD)
        .rounded_none()
        .child(key.to_string());

    let mut row = div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .px(px(16.0))
        .py(px(8.0))
        .bg(gpui::rgb(theme.bg_panel))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .hover(|s| s.bg(gpui::rgb(theme.bg_elevated)))
        .child(key_div)
        .child(icon)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(desc.to_string()),
                ),
        )
        .id(id);

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        on_activate(this, cx);
        cx.notify();
    };
    row.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    row
}

/// Right column — Project Files (MRU).
pub(super) fn mru_column(
    workspace: &Workspace,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let mut files: Vec<_> = workspace.file_tree.iter().flat_map(collect_files).collect();
    files.sort();
    files.dedup();
    let files: Vec<_> = files.into_iter().take(8).collect();

    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .children(files.into_iter().enumerate().map(|(i, path)| {
            let label = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            let keycap = format!("[{i}]");
            let rel = path
                .strip_prefix(
                    workspace
                        .root_dir
                        .as_deref()
                        .unwrap_or(std::path::Path::new("")),
                )
                .ok()
                .and_then(|p| p.to_str())
                .unwrap_or("")
                .to_string();
            let path_clone = path.clone();
            mru_row(
                cx,
                theme,
                ("mru-column", i),
                &keycap,
                render_file_icon(path.to_str().unwrap_or("file"), ICON_MD, false, theme),
                &label,
                &rel,
                move |this, cx| {
                    this.open_mru_file(i, cx);
                    let _ = path_clone;
                },
            )
        }))
}

/// A single MRU file row.
pub(super) fn mru_row<F>(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    id: (&'static str, usize),
    keycap: &str,
    icon: impl gpui::IntoElement,
    label: &str,
    rel: &str,
    on_activate: F,
) -> gpui::Stateful<Div>
where
    F: Fn(&mut EditorView, &mut gpui::Context<EditorView>) + 'static,
{
    let key_div = div()
        .px(px(4.0))
        .py(px(1.0))
        .bg(gpui::rgb(theme.bg_elevated))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(10.0))
        .text_color(gpui::rgb(theme.accent))
        .font_weight(FontWeight::BOLD)
        .rounded_none()
        .child(keycap.to_string());

    let mut row = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(6.0))
        .bg(gpui::rgb(theme.bg_panel))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .hover(|s| s.bg(gpui::rgb(theme.bg_elevated)))
        .child(key_div)
        .child(icon)
        .child(
            div()
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(rel.to_string()),
        )
        .id(id);

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        on_activate(this, cx);
        cx.notify();
    };
    row.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    row
}

/// Collect all file paths under a file tree entry (recursive).
pub(super) fn collect_files(entry: &meow_engine::workspace::FileEntry) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if !entry.is_dir {
        out.push(entry.path.clone());
    }
    for child in &entry.children {
        out.extend(collect_files(child));
    }
    out
}
