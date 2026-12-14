use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    div, px,
};

use crate::theme::Theme;
use crate::view::EditorView;

use meow_core::Mode;
use meow_engine::explorer::{ExplorerItem, FileExplorer};
use meow_engine::workspace::{FileEntry, Workspace};

pub const SIDEBAR_WIDTH: f32 = 220.0;
/// Width of the vertical indent guide line.
const INDENT_GUIDE_WIDTH: f32 = 1.0;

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
/// bottom hairline.
pub fn render_sidebar_header(root_dir: &std::path::Path, theme: &Theme) -> impl IntoElement {
    let name = root_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_uppercase();
    div()
        .px(px(10.0))
        .py(px(6.0))
        .text_xs()
        .text_color(gpui::rgb(theme.sidebar_header))
        .font_weight(FontWeight::BOLD)
        .border_b_1()
        .border_color(gpui::rgb(theme.sidebar_border))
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
    // Crisp chevron markers (universal, non-tofu glyphs).
    let marker = if is_dir {
        if item.expanded { "▾" } else { "▸" }
    } else {
        ""
    };
    let color = if is_active {
        theme.row_active
    } else if is_dir {
        theme.row_folder
    } else {
        theme.row_file
    };
    // Depth-based horizontal padding: 10px base + 14px per nesting level.
    let depth_pad = 10.0 + (depth as f32) * 14.0;

    let mut el = div()
        .px(px(10.0))
        .py(px(3.0))
        .pl(px(depth_pad))
        .pr(px(10.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_sm()
        .text_color(gpui::rgb(color));

    // Indent guide lines: vertical 1px lines for each ancestor depth.
    for _ in 0..depth {
        el = el.child(
            div()
                .w(px(INDENT_GUIDE_WIDTH))
                .h(px(12.0))
                .bg(Background::from(gpui::rgb(theme.border)))
                .mr(px(2.0)),
        );
    }

    // Folder chevron or file color dot.
    if is_dir {
        el = el.child(marker).child(" ").child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(item.name.clone()),
        );
    } else {
        el = el
            .child(
                div()
                    .w(px(6.0))
                    .h(px(6.0))
                    .rounded_full()
                    .bg(Background::from(gpui::rgb(Theme::file_dot_color(
                        &item.path,
                    ))))
                    .mr(px(6.0)),
            )
            .child(item.name.clone());
    }

    if is_sel {
        el = el
            .bg(Background::from(gpui::rgb(theme.row_selected_bg)))
            .border_l_2()
            .border_color(gpui::rgb(theme.row_selected_accent));
    } else if is_active {
        el = el.font_weight(FontWeight::BOLD);
    }
    el
}

/// Render the flattened explorer item list with indentation, expand/collapse
/// markers, selection highlighting, and active-file bolding.
///
/// `is_explorer` (derived from `mode`) gates folder toggling and row
/// selection: outside `Mode::FileExplorer` the tree is read-only, though
/// clicking a file still opens it.
pub fn render_explorer_items(
    items: &[ExplorerItem],
    selected: usize,
    active_path: Option<&std::path::Path>,
    mode: Mode,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Vec<Div> {
    let is_explorer = matches!(mode, Mode::FileExplorer);
    if items.is_empty() {
        return vec![
            div()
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
            let is_sel = is_explorer && i == selected;
            let is_active = active_path.map(|p| item.path == p).unwrap_or(false);
            let mut el = row_base(item, is_sel, is_active, item.depth, theme);
            let path = item.path.clone();
            let is_dir = item.is_dir;
            el.interactivity()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.explorer_select(i);
                    if is_dir {
                        if is_explorer {
                            this.explorer_toggle_dir();
                        }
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
    mode: Mode,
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
        .children(render_explorer_items(
            &items,
            selected,
            active_path,
            mode,
            theme,
            cx,
        ))
        .child(if let Some(explorer) = explorer {
            render_explorer_prompt(explorer, theme)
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
