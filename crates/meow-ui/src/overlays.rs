use gpui::{
    Background, Div, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Styled, div, px,
};
use meow_core::Mode;
use meow_engine::{
    vim::VimEngine,
    workspace::{FileEntry, Workspace},
};

use crate::icons::file_icon;
use crate::theme::Theme;
use crate::view::EditorView;

/// A full-window dimmed backdrop that wraps a centered overlay card
/// (fuzzy finder, live grep, theme picker, command palette).
///
/// The backdrop is `.absolute().inset_0().size_full()` and attached directly
/// as a child of the `.relative().size_full()` root container, so it renders
/// dead-center over the whole window — on the Home Screen or in an open file
/// — instead of being laid out to the right of the flex `main_panel`.
///
/// `on_backdrop` runs when the dimmed area (not the card) is clicked.
pub fn modal_backdrop<F>(cx: &mut gpui::Context<EditorView>, card: Div, on_backdrop: F) -> Div
where
    F: Fn(&mut EditorView, &mut gpui::Context<EditorView>) + 'static,
{
    div()
        .absolute()
        .inset_0()
        .size_full()
        .bg(Background::from(gpui::Rgba {
            r: 0x00 as f32 / 255.0,
            g: 0x00 as f32 / 255.0,
            b: 0x00 as f32 / 255.0,
            a: 0.55,
        }))
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                on_backdrop(this, cx);
            }),
        )
        .child(card.on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        }))
}

/// Render the command input bar (`:`). A flow element meant to be placed just
/// above the status bar.
pub fn render_command_bar(vim: &VimEngine, theme: &Theme) -> Div {
    div()
        .h(px(26.0))
        .bg(Background::from(gpui::rgb(theme.status_bg)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border))
        .flex()
        .items_center()
        .pl(px(10.0))
        .child(
            div()
                .text_color(gpui::rgb(theme.mode_command))
                .font_weight(FontWeight::BOLD)
                .child(":"),
        )
        .child(
            div()
                .text_color(gpui::rgb(theme.foreground))
                .child(vim.command_buf.clone()),
        )
        .child(render_cursor_block(theme))
}

/// Render the search input bar (`/` or `?`). A flow element meant to be placed
/// just above the status bar.
pub fn render_search_bar(vim: &VimEngine, theme: &Theme) -> Div {
    let prefix = match vim.mode {
        Mode::Search { forward: true } => "/",
        Mode::Search { forward: false } => "?",
        _ => "",
    };
    let indicator = match vim.mode {
        Mode::Search { forward: true } => " ↓",
        Mode::Search { forward: false } => " ↑",
        _ => "",
    };
    div()
        .h(px(26.0))
        .bg(Background::from(gpui::rgb(theme.status_bg)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border))
        .flex()
        .items_center()
        .pl(px(10.0))
        .child(
            div()
                .text_color(gpui::rgb(theme.cursor))
                .font_weight(FontWeight::BOLD)
                .child(prefix),
        )
        .child(
            div()
                .text_color(gpui::rgb(theme.foreground))
                .child(vim.search_buf.clone()),
        )
        .child(render_cursor_block(theme))
        .child(
            div()
                .text_color(gpui::rgb(theme.gutter_fg))
                .child(indicator),
        )
}

/// A small blinking block cursor painted after the input text.
fn render_cursor_block(theme: &Theme) -> impl IntoElement {
    div()
        .w(px(8.0))
        .h(px(16.0))
        .bg(Background::from(gpui::rgb(theme.foreground)))
        .ml(px(2.0))
}

/// Centered fuzzy file picker modal, floated with the anchored element.
///
/// 580px wide card with dimmed backdrop, virtualized result list (14 rows),
/// crisp file icons, and match count badge.
pub fn render_file_picker(
    _window: &gpui::Window,
    vim: &VimEngine,
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let matches = fuzzy_match(&vim.command_buf, &workspace.file_tree);
    let match_count = matches.len();

    let root_dir = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));

    let card = div()
        .w(px(580.0))
        .max_w(gpui::relative(0.85))
        .h(px(340.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_focus))
        .rounded(gpui::px(12.0))
        .flex()
        .flex_col()
        .child(
            // Top input bar: 42px, magnifying glass + query + match count.
            div()
                .h(px(42.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .px(px(14.0))
                .child(
                    div()
                        .text_color(gpui::rgb(theme.mode_command))
                        .font_weight(FontWeight::BOLD)
                        .child(">"),
                )
                .child(
                    div()
                        .text_color(gpui::rgb(theme.foreground))
                        .flex_1()
                        .child(vim.command_buf.clone()),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.gutter_fg))
                        .child(format!("{match_count} files")),
                ),
        )
        .child(
            // Virtualized result list: 14 rows, selected row highlighted.
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .children(matches.into_iter().enumerate().take(14).map(|(i, entry)| {
                    let path = entry.path.clone();
                    let is_dir = entry.is_dir;
                    let is_sel = i == vim.file_picker_selected;
                    let rel = path
                        .strip_prefix(root_dir)
                        .ok()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.to_string_lossy().to_string());
                    let mut row = div()
                        .id(("file-picker-row", i))
                        .px(px(12.0))
                        .py(px(3.0))
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .cursor_pointer()
                        .rounded(gpui::px(6.0))
                        .text_size(px(13.0))
                        .bg(if is_sel {
                            Background::from(gpui::rgb(theme.row_selected_bg))
                        } else {
                            Background::from(gpui::rgb(theme.bg_panel))
                        })
                        .border_l(if is_sel { px(2.0) } else { px(0.0) })
                        .border_color(if is_sel {
                            gpui::rgb(theme.accent)
                        } else {
                            gpui::rgb(theme.bg_panel)
                        })
                        .text_color(gpui::rgb(if is_sel {
                            theme.foreground
                        } else if is_dir {
                            theme.row_folder
                        } else {
                            theme.row_file
                        }))
                        .child(file_icon(&entry.path, 14.0))
                        .child(div().flex_1().child(rel.clone()))
                        .child({
                            let parent_rel = entry
                                .path
                                .parent()
                                .and_then(|p| p.to_str())
                                .unwrap_or("")
                                .to_string();
                            let root_str = root_dir.to_str().unwrap_or("");
                            let parent_rel = if !root_str.is_empty() {
                                parent_rel
                                    .strip_prefix(root_str)
                                    .unwrap_or(&parent_rel)
                                    .trim_start_matches('/')
                                    .to_string()
                            } else {
                                parent_rel
                            };
                            div()
                                .text_size(px(11.0))
                                .text_color(gpui::rgb(theme.gutter_fg))
                                .child(parent_rel)
                        });
                    let click_handler =
                        cx.listener(move |this: &mut EditorView, _event, _window, mut_cx| {
                            this.open_file(path.clone(), mut_cx);
                            mut_cx.stop_propagation();
                        });
                    row.interactivity().on_click(click_handler);
                    row
                })),
        )
        .child(
            // Slim footer hint.
            div()
                .h(px(26.0))
                .flex()
                .items_center()
                .px(px(14.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.gutter_fg))
                .child("↑↓ navigate  •  ↵ open  •  Esc close"),
        );

    modal_backdrop(cx, card, |this, cx| {
        this.session.vim.mode = Mode::Normal;
        cx.notify();
    })
}

/// Simple fuzzy filter: case-insensitive substring match over file paths.
fn fuzzy_match(query: &str, tree: &[FileEntry]) -> Vec<FileEntry> {
    let mut matches: Vec<FileEntry> = Vec::new();
    let q = query.to_lowercase();
    for entry in tree {
        if q.is_empty() || entry.name.to_lowercase().contains(&q) {
            matches.push(entry.clone());
        }
        matches.extend(fuzzy_match(query, &entry.children));
    }
    matches
}
