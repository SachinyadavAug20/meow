use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Stateful,
    Styled, UniformListScrollHandle, Window, div, px,
};

use crate::theme::Theme;
use crate::tokens::{CELL_PAD_X, HEADER_ROW_H, ICON_MD, SIDEBAR_HEADER_BTN_SIZE, TEXT_CHROME};
use crate::view::EditorView;

use crate::icons::{collapse_all_icon, plus_icon, refresh_icon};
use meow_engine::explorer::FileExplorer;
use meow_engine::workspace::Workspace;

pub const SIDEBAR_WIDTH: f32 = crate::tokens::SIDEBAR_W;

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
    hovered_sidebar_btn: Option<&'static str>,
    cx: &mut Context<EditorView>,
) -> Div {
    let name = root_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_uppercase();
    div()
        .h(px(HEADER_ROW_H))
        .flex_shrink_0()
        .px(px(CELL_PAD_X))
        .flex()
        .items_center()
        .justify_between()
        .text_size(px(TEXT_CHROME))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_secondary))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(name)
        .child(div().flex_1().min_w_0())
        .child(header_action_button(
            cx,
            theme,
            "sidebar-btn-new-file",
            "New file",
            plus_icon(ICON_MD).text_color(gpui::rgb(theme.fg_secondary)),
            move |this, cx| this.explorer_new_file(cx),
            hovered_sidebar_btn == Some("sidebar-btn-new-file"),
        ))
        .child(header_action_button(
            cx,
            theme,
            "sidebar-btn-collapse-all",
            "Collapse all",
            collapse_all_icon(ICON_MD, theme.fg_secondary),
            move |this, cx| this.explorer_collapse_all(cx),
            hovered_sidebar_btn == Some("sidebar-btn-collapse-all"),
        ))
        .child(header_action_button(
            cx,
            theme,
            "sidebar-btn-refresh",
            "Refresh",
            refresh_icon(ICON_MD, theme.fg_secondary),
            move |this, cx| {
                this.session.workspace.build_file_tree();
                if let Some(e) = &mut this.session.explorer {
                    e.refresh();
                }
                this.session.workspace.set_status("File tree refreshed");
                cx.notify();
            },
            hovered_sidebar_btn == Some("sidebar-btn-refresh"),
        ))
}

/// A small, subtle icon button in the explorer header.
///
/// Flat `22×22` ghost icon button with transparent background — no boxed dark
/// surface — so the `34px` Explorer header looks sharp and uncluttered. Icon
/// is rendered as a centered SVG; `flex_shrink_0()` keeps it from being
/// squeezed by sibling content. Hover shows a crisp tooltip pill (label) and
/// sets `EditorView.hovered_sidebar_btn` so the tooltip can be rendered
/// outside the button.
fn header_action_button<F>(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    icon: gpui::Svg,
    on_activate: F,
    hovered: bool,
) -> Stateful<Div>
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    let mut btn = div()
        .id(id)
        .w(px(SIDEBAR_HEADER_BTN_SIZE))
        .h(px(SIDEBAR_HEADER_BTN_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .cursor_pointer()
        .flex_shrink_0()
        .relative()
        .text_color(if hovered {
            gpui::rgb(theme.fg_primary)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if hovered {
            Background::from(gpui::rgb(theme.bg_hover))
        } else {
            Background::from(gpui::transparent_black())
        })
        .child(icon);

    // Tooltip pill, rendered only while this button is hovered.
    if hovered {
        btn = btn.child(
            div()
                .absolute()
                .left(px(30.0))
                .top(px(2.0))
                .px(px(7.0))
                .py(px(3.0))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(label.to_string()),
        );
    }

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        on_activate(this, cx);
        cx.notify();
    };
    let hover_handler = move |this: &mut EditorView,
                              hovered: &bool,
                              _window: &mut Window,
                              cx: &mut gpui::Context<EditorView>| {
        if *hovered {
            this.hovered_sidebar_btn = Some(id);
        } else if this.hovered_sidebar_btn == Some(id) {
            this.hovered_sidebar_btn = None;
        }
        cx.notify();
    };
    btn.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    btn.interactivity().on_hover(cx.listener(hover_handler));
    btn
}

pub fn render_sidebar(
    workspace: &Workspace,
    explorer: Option<&FileExplorer>,
    git_status: &meow_engine::git_status::GitStatus,
    theme: &Theme,
    scroll_handle: &UniformListScrollHandle,
    hovered_sidebar_btn: Option<&'static str>,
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
        .child(render_sidebar_header(
            root_dir,
            theme,
            hovered_sidebar_btn,
            cx,
        ))
        // Explorer inline prompt sits directly below the header row (right
        // under the user's cursor when they click "+") and above the tree
        // list, so clicking "+" gives instant feedback.
        .child(if let Some(explorer) = explorer {
            if explorer.prompt.is_some() {
                crate::sidebar_prompt::render_explorer_prompt(explorer, cx, theme)
            } else {
                div()
            }
        } else {
            div()
        })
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
}
