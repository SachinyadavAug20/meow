//! File picker and Quick Open find widget overlays.

use crate::icons::render_file_icon;
use crate::modal_shell::{
    close_modal, modal_card, modal_footer, modal_list, modal_row, modal_shell, query_text_div,
    result_count_badge, search_header, search_icon_div,
};
use crate::theme::Theme;
use crate::view::EditorView;
use gpui::{
    Div, InteractiveElement, MouseButton, ParentElement, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_engine::VimEngine;
use meow_engine::palette::PaletteRegistry;
use meow_engine::workspace::{FileEntry, Workspace};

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
                    .text_color(if is_sel {
                        gpui::rgb(0x10131B)
                    } else {
                        gpui::rgb(theme.fg_secondary)
                    })
                    .child(cmd.title.clone());
                row.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this: &mut EditorView, _event, _window, mut_cx| {
                        this.palette_execute(&cmd_id, mut_cx);
                        mut_cx.stop_propagation();
                    }),
                )
            })
            .collect();
        (
            search_icon_div(theme, ">"),
            "Type a command…",
            rows,
            Some(result_count_badge(match_count, "commands", theme.fg_muted)),
        )
    } else if is_goto_line_mode {
        let row = modal_row(theme, true)
            .id("goto-line-row")
            .text_color(gpui::rgb(0x10131B))
            .child(format!("Go to line {}", filter))
            .child(
                div()
                    .flex_1()
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child("Press Enter to jump"),
            );
        let rows: Vec<Stateful<Div>> = vec![row.on_mouse_down(
            MouseButton::Left,
            cx.listener(|_this, _event, _window, mut_cx| {
                mut_cx.stop_propagation();
            }),
        )];
        (search_icon_div(theme, ":"), "Line number…", rows, None)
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
                    0x10131B
                } else if is_dir {
                    theme.row_folder
                } else {
                    theme.row_file
                };
                // On the Mint selected row, tint the leading file/folder icon
                // dark (#10131B) so it doesn't read as faint white-on-mint.
                let name = entry.path.to_str().unwrap_or("file");
                let row = modal_row(theme, is_sel)
                    .id(("picker-row", i))
                    .text_color(gpui::rgb(text_color))
                    .child(render_file_icon(name, 14.0, is_sel, theme))
                    .child(div().flex_1().child(rel.clone()))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(if is_sel {
                                gpui::rgb(0x10131B)
                            } else {
                                gpui::rgb(theme.gutter_fg)
                            })
                            .child(parent_rel),
                    );

                let row = if is_sel {
                    row.text_color(gpui::rgb(0x10131B))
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
            })
            .collect();
        (
            search_icon_div(theme, ">"),
            "Find a file…",
            rows,
            Some(result_count_badge(match_count, "files", theme.fg_muted)),
        )
    };

    let card = modal_card(theme, false)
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
                .track_scroll(scroll_handle),
        )
        .child(modal_footer(
            theme,
            div().child("↑↓ navigate  •  ↵ select  •  `>` commands  •  `:` line  •  Esc close"),
        ));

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
