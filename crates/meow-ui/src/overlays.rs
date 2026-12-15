use gpui::{
    Background, Corner, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    div, point, px,
};
use meow_core::Mode;
use meow_engine::{
    vim::VimEngine,
    workspace::{FileEntry, Workspace},
};

use crate::icons::file_icon;
use crate::theme::Theme;
use crate::view::EditorView;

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
pub fn render_file_picker(
    window: &gpui::Window,
    vim: &VimEngine,
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let bounds = window.bounds();
    let cx0 = (bounds.size.width.to_f64() as f32 - 520.0) / 2.0;
    let cy0 = (bounds.size.height.to_f64() as f32 - 240.0) / 2.0;
    let matches = fuzzy_match(&vim.command_buf, &workspace.file_tree);

    let picker = gpui::anchored()
        .position(point(px(cx0), px(cy0)))
        .anchor(Corner::TopLeft)
        .child(
            div()
                .w(px(520.0))
                .h(px(240.0))
                .bg(Background::from(gpui::rgb(theme.sidebar_bg)))
                .border_1()
                .border_color(gpui::rgb(theme.border))
                .rounded(gpui::px(12.0))
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(px(26.0))
                        .flex()
                        .items_center()
                        .pl(px(10.0))
                        .child(
                            div()
                                .text_color(gpui::rgb(theme.mode_command))
                                .font_weight(FontWeight::BOLD)
                                .child(">"),
                        )
                        .child(
                            div()
                                .text_color(gpui::rgb(theme.foreground))
                                .child(vim.command_buf.clone()),
                        ),
                )
                .child(div().flex_1().min_h_0().overflow_hidden().children(
                    matches.into_iter().enumerate().take(10).map(|(i, entry)| {
                        let path = entry.path.clone();
                        let mut row = div()
                            .id(("file-picker-row", i))
                            .px(px(10.0))
                            .py(px(2.0))
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .rounded(gpui::px(6.0))
                            .text_color(gpui::rgb(if entry.is_dir {
                                theme.row_folder
                            } else {
                                theme.row_file
                            }))
                            .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_elevated))))
                            .child(file_icon(&entry.path, 12.0))
                            .child(entry.name.clone());
                        let click_handler =
                            cx.listener(move |this: &mut EditorView, _event, _window, mut_cx| {
                                this.open_file(path.clone(), mut_cx);
                                mut_cx.stop_propagation();
                            });
                        row.interactivity().on_click(click_handler);
                        row
                    }),
                )),
        );

    div().child(picker)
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
