use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::icons::{IconKind, file_icon, icon};
use crate::theme::Theme;
use crate::view::EditorView;

use meow_engine::explorer::{ExplorerItem, FileExplorer};
use meow_engine::workspace::{FileEntry, Workspace};

pub const SIDEBAR_WIDTH: f32 = 244.0;
/// Width of the vertical indent guide line.
const INDENT_GUIDE_WIDTH: f32 = 1.0;
/// Height of a single explorer row.
const ROW_HEIGHT: f32 = 28.0;

/// Sidebar container (shown only when `sidebar_open`).
pub fn render_sidebar_container(theme: &Theme) -> Div {
    div()
        .w(px(SIDEBAR_WIDTH))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .flex_col()
        .min_h_0()
        .overflow_hidden()
}

/// Sidebar header showing the uppercased root directory name with a subtle
/// bottom hairline.
pub fn render_sidebar_header(root_dir: &std::path::Path, theme: &Theme) -> impl IntoElement {
    let name = root_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_uppercase();
    div()
        .h(px(38.0))
        .px(px(10.0))
        .py(px(8.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_xs()
        .text_color(gpui::rgb(theme.sidebar_header))
        .font_weight(FontWeight::BOLD)
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(name)
}

/// Style a single flattened explorer row (no click handling).
///
/// Uses crisp chevrons (▾/▸) for folders and 6px colored dots for files — no
/// Nerd Font glyphs that render as tofu boxes.
fn row_base(
    item: &ExplorerItem,
    is_sel: bool,
    is_active: bool,
    depth: usize,
    theme: &Theme,
) -> Div {
    let is_dir = item.is_dir;
    let color = if is_active {
        theme.row_active
    } else if is_dir {
        theme.row_folder
    } else {
        theme.row_file
    };

    let mut el = div()
        .h(px(ROW_HEIGHT))
        .mx(px(6.0)) // pill inset so the highlight never touches panel edges
        .px(px(10.0))
        .py(px(2.0))
        .flex()
        .items_center()
        .gap(px(8.0)) // between chevron/icon and filename
        .cursor_pointer()
        .rounded(gpui::px(6.0))
        .text_sm()
        .text_color(gpui::rgb(color))
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_elevated))));

    // Indent guide lines: vertical 1px lines for each ancestor depth.
    for _ in 0..depth {
        el = el.child(
            div()
                .w(px(INDENT_GUIDE_WIDTH))
                .h(px(12.0))
                .bg(Background::from(gpui::rgb(theme.border_subtle)))
                .mr(px(2.0)),
        );
    }

    // Folder icon (open when expanded) + chevron, or file SVG icon.
    if is_dir {
        let folder_kind = if item.expanded {
            IconKind::FolderOpen
        } else {
            IconKind::Folder
        };
        let marker = if item.expanded { "▾" } else { "▸" };
        el = el
            .child(marker)
            .child(icon(folder_kind, 15.0, theme.row_folder))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(item.name.clone()),
            );
    } else {
        el = el
            .child(file_icon(&item.path, 15.0))
            .child(item.name.clone());
    }

    if is_sel {
        el = el.bg(Background::from(gpui::rgb(theme.row_selected_bg)));
    } else if is_active {
        el = el.font_weight(FontWeight::BOLD);
    }
    el
}
/// markers, selection highlighting, and active-file bolding.
///
/// Every row is always clickable regardless of the current vim mode: clicking
/// a folder selects + expands/collapses it immediately, and clicking a file
/// opens it in the editor. `cx.notify()` is always invoked so the UI refreshes.
pub fn render_explorer_items(
    items: &[ExplorerItem],
    selected: usize,
    active_path: Option<&std::path::Path>,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Vec<Stateful<Div>> {
    if items.is_empty() {
        return vec![
            div()
                .id("tree-empty")
                .px(px(10.0))
                .py(px(6.0))
                .text_xs()
                .text_color(gpui::rgb(theme.row_empty))
                .child("(empty folder)"),
        ];
    }

    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_sel = i == selected;
            let is_active = active_path.map(|p| item.path == p).unwrap_or(false);
            let mut el = row_base(item, is_sel, is_active, item.depth, theme).id(("tree-row", i));
            let path = item.path.clone();
            let is_dir = item.is_dir;
            el.interactivity()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if is_dir {
                        this.explorer_select(i, cx);
                        this.explorer_toggle_dir(cx);
                    } else {
                        this.open_file(path.clone(), cx);
                    }
                }));
            el
        })
        .collect()
}

/// Build the sidebar from a `Workspace` plus its optional `FileExplorer`.
///
/// Always renders the same clean vertical lazy tree, whether the explorer is
/// focused (`Mode::FileExplorer`) or not. Returns the container `Div` with
/// header, rows, and inline prompt as children.
pub fn render_sidebar(
    workspace: &Workspace,
    explorer: Option<&FileExplorer>,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let root_dir = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));
    let active_path = workspace.active_buffer().and_then(|b| b.path.as_deref());

    let items: Vec<ExplorerItem> = if let Some(explorer) = explorer {
        explorer.items.clone()
    } else {
        flatten_file_tree(&workspace.file_tree)
    };
    let selected = explorer.map(|e| e.selected).unwrap_or(0);

    render_sidebar_container(theme)
        .child(render_sidebar_header(root_dir, theme))
        // Scrollable tree list: fills remaining height and scrolls long
        // expanded trees without clipping or jumping. Header stays fixed.
        .child(
            div()
                .id("explorer-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(render_explorer_items(
                    &items,
                    selected,
                    active_path,
                    theme,
                    cx,
                )),
        )
        .child(if let Some(explorer) = explorer {
            if explorer.prompt.is_some() {
                render_explorer_prompt(explorer, theme)
            } else {
                div()
            }
        } else {
            div()
        })
}

/// Render the active inline explorer prompt (create / rename / delete) at the
/// bottom of the sidebar with high-contrast text.
pub fn render_explorer_prompt(explorer: &FileExplorer, theme: &Theme) -> Div {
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
        .text_color(gpui::rgb(theme.prompt_label))
        .font_weight(FontWeight::BOLD)
        .child(label)
        .child(" ")
        .child(
            div()
                .text_color(gpui::rgb(theme.prompt_input))
                .child(prompt.buf.clone()),
        )
}

/// Flatten a recursive `FileEntry` tree into depth-first `ExplorerItem`s.
///
/// Every directory is collapsed (`expanded: false`) so the result is a
/// read-only, depth-indented flat list suitable for sidebar display outside
/// `Mode::FileExplorer`.
fn flatten_file_tree(entries: &[FileEntry]) -> Vec<ExplorerItem> {
    let mut items = Vec::new();
    flatten_entry(entries, 0, &mut items);
    items
}

fn flatten_entry(entries: &[FileEntry], depth: usize, out: &mut Vec<ExplorerItem>) {
    for entry in entries {
        out.push(ExplorerItem {
            path: entry.path.clone(),
            name: entry.name.clone(),
            is_dir: entry.is_dir,
            depth,
            expanded: false,
        });
        if entry.is_dir {
            flatten_entry(&entry.children, depth + 1, out);
        }
    }
}
