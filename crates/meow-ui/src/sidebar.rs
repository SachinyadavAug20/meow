use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    div, px,
};

use crate::theme::Theme;
use crate::view::EditorView;

use meow_core::Mode;
use meow_engine::explorer::{ExplorerItem, FileExplorer};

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

/// Sidebar header showing the uppercased root directory name with a subtle
/// bottom border.
pub fn render_sidebar_header(root_dir: &std::path::Path) -> impl IntoElement {
    let name = root_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_uppercase();
    div()
        .px(px(10.0))
        .py(px(6.0))
        .text_xs()
        .text_color(gpui::rgb(0x7aa2f7))
        .font_weight(FontWeight::BOLD)
        .border_b_1()
        .border_color(gpui::rgb(0x292e42))
        .child(name)
}

/// Style a single flattened explorer row (no click handling).
fn row_base(item: &ExplorerItem, is_sel: bool, is_active: bool, depth_pad: f32) -> Div {
    let is_dir = item.is_dir;
    let marker = if is_dir {
        if item.expanded { "▾ " } else { "▸ " }
    } else {
        "  "
    };
    let color = if is_active {
        0xc0caf5
    } else if is_dir {
        0x7aa2f7
    } else {
        0xa9b1d6
    };
    let mut el = div()
        .px(px(10.0))
        .py(px(3.0))
        .pl(px(depth_pad))
        .pr(px(10.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_sm()
        .text_color(gpui::rgb(color))
        .child(marker)
        .child(if is_dir { "📁 " } else { "📄 " })
        .child(item.name.clone());
    if is_sel {
        el = el
            .bg(Background::from(gpui::rgb(0x24283b)))
            .border_l_2()
            .border_color(gpui::rgb(0x7aa2f7));
    } else if is_active {
        el = el.font_weight(FontWeight::BOLD);
    }
    el
}

/// Render the flattened explorer item list with indentation, expand/collapse
/// markers, selection highlighting, and active-file bolding.
pub fn render_explorer_items(
    explorer: &FileExplorer,
    active_path: Option<&std::path::Path>,
    mode: Mode,
    cx: &mut Context<EditorView>,
) -> Vec<Div> {
    let is_explorer = matches!(mode, Mode::FileExplorer);
    if explorer.items.is_empty() {
        return vec![
            div()
                .px(px(10.0))
                .py(px(6.0))
                .text_xs()
                .text_color(gpui::rgb(0x565f89))
                .child("(empty folder)"),
        ];
    }

    explorer
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_sel = i == explorer.selected;
            let is_active = active_path.map(|p| item.path == p).unwrap_or(false);
            let depth_pad = 10.0 + (item.depth as f32) * 14.0;
            let mut el = row_base(item, is_sel, is_active, depth_pad);
            let path = item.path.clone();
            let is_dir = item.is_dir;
            el.interactivity()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.explorer_select(i);
                    if is_dir {
                        this.explorer_toggle_dir();
                    } else if is_explorer {
                        this.open_file(path.clone(), cx);
                    }
                }));
            el
        })
        .collect()
}

/// Render the active inline explorer prompt (create / rename / delete) at the
/// bottom of the sidebar with high-contrast text.
pub fn render_explorer_prompt(explorer: &FileExplorer) -> Div {
    let Some(prompt) = &explorer.prompt else {
        return div();
    };
    let label = match prompt.action {
        meow_engine::explorer::ExplorerAction::Create => "New file:",
        meow_engine::explorer::ExplorerAction::Rename => "Rename:",
        meow_engine::explorer::ExplorerAction::Delete => "Delete? (y/n)",
    };
    div()
        .px(px(10.0))
        .py(px(4.0))
        .text_xs()
        .text_color(gpui::rgb(0xc0caf5))
        .font_weight(FontWeight::BOLD)
        .child(label)
        .child(" ")
        .child(
            div()
                .text_color(gpui::rgb(0x7aa2f7))
                .child(prompt.buf.clone()),
        )
}

/// Legacy recursive file-tree rendering (used when the sidebar is open but
/// the interactive explorer is not focused).
pub fn render_file_entries(
    entries: &[meow_engine::workspace::FileEntry],
    cx: &mut Context<EditorView>,
) -> Vec<Div> {
    entries
        .iter()
        .map(|entry| {
            let is_dir = entry.is_dir;
            let path = entry.path.clone();
            let mut el = div()
                .px(px(10.0))
                .py(px(3.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .text_sm()
                .text_color(gpui::rgb(if is_dir { 0x7aa2f7 } else { 0xa9b1d6 }))
                .child(if is_dir { "📁 " } else { "📄 " })
                .child(entry.name.clone());
            if !is_dir {
                el.interactivity()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_file(path.clone(), cx);
                    }));
            }
            if is_dir {
                let children = render_file_entries(&entry.children, cx);
                el = el.children(children);
            }
            el
        })
        .collect()
}
