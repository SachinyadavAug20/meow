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
use crate::modal_shell::{
    close_modal, modal_card, modal_footer, modal_list, modal_row, modal_shell, query_text_div,
    result_count_badge, search_header, search_icon_div,
};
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
/// Uses the unified modal shell: dimmed backdrop, crisp elevated card,
/// uniform search header, uniform list rows, compact footer.
pub fn render_file_picker(
    _window: &gpui::Window,
    vim: &VimEngine,
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let root_dir = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));

    let matches = fuzzy_match(&vim.command_buf, root_dir, &workspace.file_tree);
    let match_count = matches.len();

    let rows = matches.into_iter().enumerate().take(14).map(|(i, entry)| {
        let path = entry.path.clone();
        let is_dir = entry.is_dir;
        let is_sel = i == vim.file_picker_selected;
        let rel = path
            .strip_prefix(root_dir)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string_lossy().to_string());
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

        let text_color = if is_sel {
            theme.foreground
        } else if is_dir {
            theme.row_folder
        } else {
            theme.row_file
        };
        let row = modal_row(theme, is_sel)
            .id(("picker-row", i))
            .text_color(gpui::rgb(text_color))
            .child(file_icon(&entry.path, 14.0))
            .child(div().flex_1().child(rel.clone()))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(gpui::rgb(theme.gutter_fg))
                    .child(parent_rel),
            );

        let row = if is_sel {
            row.text_color(gpui::rgb(theme.foreground))
                .border_l(px(2.0))
                .border_color(gpui::rgb(theme.accent))
        } else {
            row
        };

        row.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this: &mut EditorView, _event, _window, mut_cx| {
                this.open_file(path.clone(), mut_cx);
                mut_cx.stop_propagation();
            }),
        )
    });

    let card = modal_card(theme, false)
        .child(
            // Uniform search header: icon + query + count badge.
            search_header(
                theme,
                search_icon_div(theme, ">"),
                query_text_div(theme, &vim.command_buf, "Find a file…"),
                Some(result_count_badge(theme, match_count, "files")),
            ),
        )
        .child(modal_list(rows))
        .child(
            // Uniform footer bar.
            modal_footer(theme, div().child("↑↓ navigate  •  ↵ open  •  Esc close")),
        );

    modal_shell(cx, card, |this, cx| {
        close_modal(this, cx);
    })
}

/// Simple fuzzy filter: case-insensitive substring match over workspace-relative
/// file paths (so typing `ui/view` finds `crates/meow-ui/src/view.rs`).
fn fuzzy_match(query: &str, root_dir: &std::path::Path, tree: &[FileEntry]) -> Vec<FileEntry> {
    let mut matches: Vec<FileEntry> = Vec::new();
    let q = query.to_lowercase();
    for entry in tree {
        let rel = entry
            .path
            .strip_prefix(root_dir)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| entry.path.to_string_lossy().to_string());
        if q.is_empty() || rel.to_lowercase().contains(&q) {
            matches.push(entry.clone());
        }
        matches.extend(fuzzy_match(query, root_dir, &entry.children));
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;
    use meow_engine::workspace::FileEntry;

    fn entry(path: &str, is_dir: bool) -> FileEntry {
        FileEntry {
            path: std::path::PathBuf::from(path),
            name: std::path::Path::new(path)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string(),
            is_dir,
            open: false,
            children: Vec::new(),
        }
    }

    #[test]
    fn fuzzy_match_matches_workspace_relative_path() {
        let root = std::path::Path::new("/workspace");
        let tree = vec![entry("/workspace/crates/meow-ui/src/view.rs", false)];
        let matches = fuzzy_match("meow-ui/src", root, &tree);
        assert_eq!(matches.len(), 1, "should match relative path meow-ui/src");
    }

    #[test]
    fn fuzzy_match_does_not_match_on_filename_alone_when_path_differs() {
        let root = std::path::Path::new("/workspace");
        let tree = vec![entry("/workspace/other/view.rs", false)];
        let matches = fuzzy_match("meow-ui/src", root, &tree);
        assert_eq!(matches.len(), 0, "should not match non-relative query");
    }

    #[test]
    fn fuzzy_match_empty_query_matches_all() {
        let root = std::path::Path::new("/workspace");
        let tree = vec![
            entry("/workspace/a.rs", false),
            entry("/workspace/b.rs", false),
        ];
        let matches = fuzzy_match("", root, &tree);
        assert_eq!(matches.len(), 2, "empty query matches all");
    }
}
