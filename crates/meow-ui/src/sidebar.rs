use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Stateful,
    Styled, UniformListScrollHandle, Window, div, px,
};

use crate::theme::Theme;
use crate::view::EditorView;

use meow_engine::explorer::FileExplorer;
use meow_engine::workspace::Workspace;

pub const SIDEBAR_WIDTH: f32 = crate::tokens::SIDEBAR_W;

/// Sidebar header height — locked to `HEADER_ROW_H` so the top seam aligns
/// pixel-for-pixel with the Tab Bar and Activity Rail across the whole window.
const SIDEBAR_HEADER_H: f32 = crate::tokens::HEADER_ROW_H;

pub fn render_sidebar_container(theme: &Theme) -> Div {
    div()
        .w(px(SIDEBAR_WIDTH))
        .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .min_h_0()
        .overflow_hidden()
}

pub fn render_sidebar_header(
    root_dir: &std::path::Path,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let name = root_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_uppercase();
    div()
        .h(px(SIDEBAR_HEADER_H))
        .flex_shrink_0()
        .px(px(10.0))
        .py(px(8.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(0x9BA5B8))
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
        .child(header_action_button(
            cx,
            theme,
            "sidebar-btn-refresh",
            "↻",
            move |this, cx| {
                this.session.workspace.build_file_tree();
                if let Some(e) = &mut this.session.explorer {
                    e.refresh();
                }
                cx.notify();
            },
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
        .w(px(24.0))
        .h(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .cursor_pointer()
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(glyph.to_string())
        .hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_hover)))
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

pub fn render_sidebar(
    workspace: &Workspace,
    explorer: Option<&FileExplorer>,
    git_status: &meow_engine::git_status::GitStatus,
    theme: &Theme,
    scroll_handle: &UniformListScrollHandle,
    cx: &mut Context<EditorView>,
) -> Div {
    let root_dir = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));
    let active_path = workspace.active_buffer().and_then(|b| b.path.as_deref());

    let items: Vec<meow_engine::explorer::ExplorerItem> = if let Some(explorer) = explorer {
        explorer.items.clone()
    } else {
        meow_engine::workspace_tree::flatten_file_tree(&workspace.file_tree)
    };
    let selected = explorer.map(|e| e.selected).unwrap_or(0);
    let item_count = items.len();

    // Clone data needed by the 'static processor closure used by uniform_list.
    let theme_clone = theme.clone();
    let git_status_clone = git_status.clone();
    let active_path_owned: Option<std::path::PathBuf> = active_path.map(|p| p.to_path_buf());

    render_sidebar_container(theme)
        .child(render_sidebar_header(root_dir, theme, cx))
        // Scrollable tree list via GPUI's native `uniform_list` for bulletproof
        // auto-scroll: row heights are uniform (`EXPLORER_ROW_H`), so
        // `scroll_to_item` with `ScrollStrategy` always lands the selected row
        // exactly where it should be (no manual `set_offset` drift).
        .child(
            gpui::uniform_list(
                "explorer-list",
                item_count,
                cx.processor(move |_this, range: std::ops::Range<usize>, _window, cx| {
                    let items = &items;
                    let selected = selected;
                    let active_path = active_path_owned.as_deref();
                    let git_status = &git_status_clone;
                    let theme = &theme_clone;
                    range
                        .map(|i| {
                            crate::sidebar_rows::render_explorer_row_at(
                                i,
                                items,
                                selected,
                                active_path,
                                git_status,
                                theme,
                                cx,
                            )
                        })
                        .collect()
                }),
            )
            .track_scroll(scroll_handle.clone())
            .flex_1()
            .min_h_0()
            .w_full()
            .h_full(),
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
