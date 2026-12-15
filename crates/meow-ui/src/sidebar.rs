use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::icons::{IconKind, file_icon, icon};
use crate::theme::Theme;
use crate::view::EditorView;

use meow_engine::explorer::{ExplorerItem, FileExplorer};
use meow_engine::workspace::Workspace;

pub const SIDEBAR_WIDTH: f32 = 244.0;
/// Width of the vertical indent guide line.
const INDENT_GUIDE_WIDTH: f32 = 1.0;
/// Height of a single explorer row.
const ROW_HEIGHT: f32 = 28.0;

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

pub fn render_sidebar_header(
    root_dir: &std::path::Path,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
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
        .child(div().flex_1())
        .child(header_action_button(
            cx,
            theme,
            "sidebar-btn-new-file",
            "+",
            move |this, cx| this.explorer_new_file(cx),
        ))
        .child(header_action_button(
            cx,
            theme,
            "sidebar-btn-collapse-all",
            "∧",
            move |this, cx| this.explorer_collapse_all(cx),
        ))
}

/// A small, subtle icon button in the explorer header.
fn header_action_button<F>(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    id: &'static str,
    glyph: &str,
    on_activate: F,
) -> Stateful<Div>
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    let mut btn = div()
        .id(id)
        .w(px(22.0))
        .h(px(22.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(gpui::px(4.0))
        .cursor_pointer()
        .text_xs()
        .text_color(gpui::rgb(theme.sidebar_fg))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(glyph.to_string())
        .hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .text_color(gpui::rgb(theme.accent))
        });
    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        on_activate(this, cx);
        cx.notify();
    };
    btn.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    btn
}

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
        meow_engine::workspace_commands::flatten_file_tree(&workspace.file_tree)
    };
    let selected = explorer.map(|e| e.selected).unwrap_or(0);

    render_sidebar_container(theme)
        .child(render_sidebar_header(root_dir, theme, cx))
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
