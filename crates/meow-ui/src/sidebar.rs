use gpui::{
    Background, Context, Div, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};

use crate::theme::Theme;
use crate::view::EditorView;

use meow_engine::explorer::ExplorerItem;
use meow_engine::workspace::FileEntry;

pub const SIDEBAR_WIDTH: f32 = 220.0;

/// Sidebar container (shown only when `sidebar_open`).
pub fn render_sidebar_container(theme: &Theme) -> Div {
    div()
        .w(px(SIDEBAR_WIDTH))
        .bg(Background::from(gpui::rgb(theme.sidebar_bg)))
        .border_r_1()
        .border_color(gpui::rgb(theme.border))
        .flex()
        .flex_col()
        .min_h_0()
}

pub fn render_sidebar_header(_theme: &Theme) -> impl IntoElement {
    div()
        .px(px(10.0))
        .py(px(6.0))
        .text_xs()
        .text_color(gpui::rgb(0x565f89))
        .font_weight(gpui::FontWeight::BOLD)
        .child("EXPLORER")
}

/// Style a single file/tree entry (no click handling).
pub fn render_file_entry(entry: &FileEntry, _theme: &Theme) -> Div {
    div()
        .px(px(10.0))
        .py(px(3.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_sm()
        .text_color(gpui::rgb(if entry.is_dir { 0x7aa2f7 } else { 0xa9b1d6 }))
        .child(if entry.is_dir { "📁 " } else { "📄 " })
        .child(entry.name.clone())
}

/// Recursively render file-tree entries as clickable sidebar rows.
///
/// Clicking a file opens it in a buffer tab via `EditorView::open_file`.
pub fn render_file_entries(
    entries: &[FileEntry],
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Vec<Div> {
    entries
        .iter()
        .map(|entry| {
            let is_dir = entry.is_dir;
            let path = entry.path.clone();
            let mut el = render_file_entry(entry, theme);
            if !is_dir {
                el.interactivity()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_file(path.clone(), cx);
                    }));
            }
            if is_dir {
                let children = render_file_entries(&entry.children, theme, cx);
                el = el.children(children);
            }
            el
        })
        .collect()
}

/// Render the flattened explorer item list (`FileExplorer::items`) with
/// indentation, expand/collapse markers, and selection highlighting.
pub fn render_explorer_items(
    items: &[ExplorerItem],
    selected: usize,
    _theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Vec<Div> {
    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_sel = i == selected;
            let is_dir = item.is_dir;
            let marker = if is_dir {
                if item.expanded { "▾ " } else { "▸ " }
            } else {
                "  "
            };
            let mut el = div()
                .px(px(10.0))
                .py(px(3.0))
                .pl(px((item.depth as f32) * 14.0 + 4.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .text_sm()
                .text_color(gpui::rgb(if is_sel {
                    0xffffff
                } else if is_dir {
                    0x7aa2f7
                } else {
                    0xa9b1d6
                }))
                .child(marker)
                .child(if is_dir { "📁 " } else { "📄 " })
                .child(item.name.clone());
            if is_sel {
                el = el.bg(Background::from(gpui::rgb(0x3d59a1)));
            }
            let path = item.path.clone();
            let is_dir_c = is_dir;
            el.interactivity()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.explorer_select(i);
                    if is_dir_c {
                        this.explorer_toggle_dir();
                    } else {
                        this.open_file(path.clone(), cx);
                    }
                }));
            el
        })
        .collect()
}
