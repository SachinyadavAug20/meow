use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    ScrollHandle, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::theme::Theme;
use crate::view::EditorView;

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
    cx: &mut Context<EditorView>,
) -> Div {
    let name = root_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_uppercase();
    div()
        .h(px(38.0))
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
        .rounded(gpui::px(4.0))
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
    scroll_handle: &ScrollHandle,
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

    render_sidebar_container(theme)
        .child(render_sidebar_header(root_dir, theme, cx))
        // Scrollable tree list: fills remaining height and scrolls long
        // expanded trees without clipping or jumping. Header stays fixed. The
        // `ScrollHandle` lets `j`/`k`/`gg`/`G` scroll the selected row into
        // view so the cursor never lands in the void.
        .child(
            div()
                .id("explorer-scroll")
                .flex_1()
                .min_h_0()
                .w_full()
                .h_full()
                .overflow_y_scroll()
                .scrollbar_width(gpui::px(6.0))
                .track_scroll(scroll_handle)
                .px(px(6.0))
                .py(px(4.0))
                .child(
                    div()
                        .id("explorer-scroll-content")
                        .flex()
                        .flex_col()
                        .w_full()
                        .gap(px(1.0))
                        .pb(px(12.0))
                        .children(crate::sidebar_rows::render_explorer_items(
                            &items,
                            selected,
                            active_path,
                            git_status,
                            theme,
                            cx,
                        )),
                ),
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
