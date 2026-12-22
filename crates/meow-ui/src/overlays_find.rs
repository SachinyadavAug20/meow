//! File picker and Quick Open find widget overlays.
use crate::icons::{file_search_icon, render_file_icon};
use crate::modal_row::modal_row;
use crate::modal_shell::{
    close_modal, leading_icon, modal_list, query_text_div, result_count_badge, search_header,
};
use crate::overlays_fuzzy::{fuzzy_match, split_display_path};
use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
use crate::theme::Theme;
use crate::tokens::{ICON_MD, PICKER_LIST_H};
use crate::view::EditorView;
use crate::view_palette_actions::palette_execute;
use gpui::{
    Div, FontWeight, InteractiveElement, MouseButton, ParentElement, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_engine::VimEngine;
use meow_engine::palette::PaletteRegistry;
use meow_engine::workspace::Workspace;

/// Centered fuzzy file picker modal, floated with the anchored element.
///
/// Quick Open (Ctrl+P): shows file matches by default. Typing `>cmd` switches
/// to Command Palette matches; typing `:N` shows a Go to Line hint. The prefix
/// is resolved on Enter in [`crate::view_input`].
pub fn render_file_picker(
    _window: &gpui::Window,
    vim: &VimEngine,
    workspace: &Workspace,
    palette: &PaletteRegistry,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    scroll_handle: &ScrollHandle,
) -> Div {
    let root_dir = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));
    let buf = &vim.command_buf;
    let is_command_mode = buf.starts_with('>');
    let is_goto_line_mode = buf.starts_with(':');
    let filter = if is_command_mode || is_goto_line_mode {
        buf[1..].trim()
    } else {
        buf
    };
    let (header_icon, header_placeholder, rows, badge) = if is_command_mode {
        let matches = palette.filter(filter);
        let match_count = matches.len();
        let rows: Vec<Stateful<Div>> = matches
            .into_iter()
            .enumerate()
            .take(14)
            .map(|(i, cmd)| {
                let is_sel = i == vim.file_picker_selected;
                let cmd_id = cmd.id.clone();
                let row = modal_row(theme, is_sel)
                    .id(("cmd-row", i))
                    .text_color(gpui::rgb(if is_sel {
                        theme.accent_fg()
                    } else {
                        theme.fg_secondary
                    }))
                    .child(cmd.title.clone());
                row.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this: &mut EditorView, _event, _window, mut_cx| {
                        palette_execute(this, &cmd_id, mut_cx);
                        mut_cx.stop_propagation();
                    }),
                )
            })
            .collect();
        (
            leading_icon(file_search_icon(14.0, theme.accent)),
            "Type a command…",
            rows,
            Some(result_count_badge(
                vim.file_picker_selected + 1,
                &format!("/ {match_count} commands"),
                theme.fg_muted,
            )),
        )
    } else if is_goto_line_mode {
        let row = modal_row(theme, true)
            .id("goto-line-row")
            .text_color(gpui::rgb(theme.accent_fg()))
            .child(format!("Go to line {}", filter))
            .child(
                div()
                    .flex_1()
                    .text_color(gpui::rgb(theme.accent_fg()))
                    .child("Press Enter to jump"),
            );
        let rows: Vec<Stateful<Div>> = vec![row.on_mouse_down(
            MouseButton::Left,
            cx.listener(|_this, _event, _window, mut_cx| {
                mut_cx.stop_propagation();
            }),
        )];
        (
            leading_icon(file_search_icon(14.0, theme.accent)),
            "Line number…",
            rows,
            None,
        )
    } else {
        let matches = fuzzy_match(filter, root_dir, &workspace.file_tree);
        let match_count = matches.len();
        let rows: Vec<Stateful<Div>> = matches
            .into_iter()
            // Files only: hide bare directories so every row has a true file
            // icon, crisp filename, and muted right-aligned directory path
            // (like Zed / VS Code / Telescope).
            .filter(|entry| !entry.is_dir)
            .enumerate()
            .take(14)
            .map(|(i, entry)| {
                let path = entry.path.clone();
                let is_dir = entry.is_dir;
                let is_sel = i == vim.file_picker_selected;
                let rel = path
                    .strip_prefix(root_dir)
                    .ok()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.to_string_lossy().to_string());
                // Left column = filename only; right = parent dir. Full `rel`
                // still drives fuzzy matching so the row never prints the path twice.
                let (file_name, parent_dir) = split_display_path(&rel);
                let ink = theme.accent_fg();
                let text_color = if is_sel {
                    ink
                } else if is_dir {
                    theme.row_folder
                } else {
                    theme.row_file
                };
                // On the selected accent pill the leading icon is tinted with
                // `accent_fg`, so it never reads as faint ink-on-accent.
                let name = entry.path.to_str().unwrap_or("file");
                let row = modal_row(theme, is_sel)
                    .id(("picker-row", i))
                    .text_color(gpui::rgb(text_color))
                    .child(
                        div()
                            .w(px(ICON_MD))
                            .h(px(ICON_MD))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .child(render_file_icon(name, ICON_MD, is_sel, theme)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .font_weight(FontWeight::MEDIUM)
                            .child(file_name),
                    )
                    .child(
                        div()
                            // Consistent right padding so directory paths line up.
                            .pr(px(12.0))
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_right()
                            .text_size(px(11.0))
                            .text_color(gpui::rgb(if is_sel { ink } else { theme.fg_secondary }))
                            .child(parent_dir),
                    );
                let row = if is_sel {
                    row.border_l(px(2.0)).border_color(gpui::rgb(theme.accent))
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
            })
            .collect();
        (
            leading_icon(file_search_icon(14.0, theme.accent)),
            "Find a file…",
            rows,
            Some(result_count_badge(
                vim.file_picker_selected + 1,
                &format!("/ {match_count} files"),
                theme.fg_muted,
            )),
        )
    };
    let card = sheet_card(theme, false)
        .child(search_header(
            theme,
            header_icon,
            query_text_div(theme, buf, header_placeholder),
            badge,
        ))
        .child(
            modal_list(rows)
                .id("file-picker-list")
                .overflow_y_scroll()
                .track_scroll(scroll_handle)
                .h(px(PICKER_LIST_H)),
        )
        .child(render_picker_footer(
            theme,
            &[
                ("↑↓", "navigate"),
                ("↵", "open"),
                (">", "commands"),
                (":", "line"),
                ("Esc", "close"),
            ],
        ));

    modal_sheet(cx, card, theme, |this, cx| {
        close_modal(this, cx);
    })
}

#[cfg(test)]
mod tests {
    use crate::overlays_fuzzy::{fuzzy_match, split_display_path};
    use meow_engine::workspace::FileEntry;

    fn entry(path: &str, is_dir: bool) -> FileEntry {
        FileEntry {
            path: std::path::PathBuf::from(path),
            name: std::path::Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string()),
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

    /// Regression: a row must show the basename on the left and only the
    /// parent directory on the right — never the full path twice.
    #[test]
    fn split_display_path_separates_basename_from_parent_without_duplication() {
        let (name, parent) = split_display_path("crates/meow-core/src/syntax/rust.rs");
        assert_eq!(name, "rust.rs");
        assert_eq!(parent, "crates/meow-core/src/syntax");
        assert!(
            !parent.contains(&name),
            "parent column must not repeat the filename"
        );
        assert!(
            !name.contains('/'),
            "filename column must not repeat any directory"
        );
    }

    #[test]
    fn split_display_path_handles_root_level_files() {
        let (name, parent) = split_display_path("README.md");
        assert_eq!(name, "README.md");
        assert_eq!(parent, "", "root-level files have no parent column");
    }
}
