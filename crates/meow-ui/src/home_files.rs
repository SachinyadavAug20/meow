use crate::icons::render_file_icon;
use crate::theme::Theme;
use crate::view::EditorView;
use gpui::{
    Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, Window,
    div, px,
};
use meow_engine::workspace::Workspace;
use std::path::PathBuf;
// True if `path` is a transient image artifact that should be de-prioritized.
fn is_image_artifact(path: &std::path::Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg"
    )
}
// Returns `true` if `path` is a real source/markdown/config file worth surfacing on the Home Screen.
fn is_source_file(path: &std::path::Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "rs" | "toml"
            | "md"
            | "markdown"
            | "json"
            | "yaml"
            | "yml"
            | "go"
            | "py"
            | "ts"
            | "tsx"
            | "js"
            | "jsx"
            | "c"
            | "h"
            | "cpp"
            | "hpp"
            | "lock"
            | "txt"
            | "gitignore"
    )
}
// Single source of truth: MRU recent files first, then workspace files sorted,
// deduplicated, capped at 8 entries. Image artifacts are de-prioritized.
pub fn home_file_entries(workspace: &Workspace, recent: &[PathBuf]) -> Vec<PathBuf> {
    let mut workspace_files: Vec<PathBuf> =
        workspace.file_tree.iter().flat_map(collect_files).collect();
    workspace_files.sort();
    // Filter out recent entries that no longer exist on disk as a regular
    // file. Resolve relative paths against `root_dir` before checking
    // `.is_file()` (workspace, not `cwd`). Using `.is_file()` (not just
    // `.exists()`) ensures directories, broken symlinks, and other non-file
    // entries can never appear as phantom recent files.
    let recent: Vec<PathBuf> = recent
        .iter()
        .filter(|p| {
            let resolved = if p.is_relative() {
                workspace
                    .root_dir
                    .as_deref()
                    .map(|root| root.join(p))
                    .unwrap_or_else(|| p.to_path_buf())
            } else {
                p.to_path_buf()
            };
            resolved.is_file()
        })
        .cloned()
        .collect();
    let mut entries: Vec<PathBuf> = Vec::with_capacity(8);

    // First pass: source/markdown/config files (real project files).
    for path in recent.iter().chain(workspace_files.iter()) {
        if entries.len() == 8 {
            break;
        }
        if !entries.contains(path) && is_source_file(path) {
            entries.push(path.clone());
        }
    }
    // Second pass: image artifacts and misc files.
    for path in recent.iter().chain(workspace_files.iter()) {
        if entries.len() == 8 {
            break;
        }
        if !entries.contains(path) && is_image_artifact(path) {
            entries.push(path.clone());
        }
    }
    // Third pass: anything still not added (non-source, non-image files).
    for path in recent.iter().chain(workspace_files.iter()) {
        if entries.len() == 8 {
            break;
        }
        if !entries.contains(path) {
            entries.push(path.clone());
        }
    }
    entries
}
// Map a Home Screen digit key ('1'..'8') to a zero-based row index.
pub(crate) fn home_digit_index(ch: char) -> Option<usize> {
    let digit = ch.to_digit(10)? as usize;
    if (1..=8).contains(&digit) {
        Some(digit - 1)
    } else {
        None
    }
}
// Recent / project files card: up to 8 files, 34px rows.
pub fn recent_files_card(
    workspace: &Workspace,
    recent: &[PathBuf],
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let files = home_file_entries(workspace, recent);
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .children(if files.is_empty() {
            // Empty state: a single subtle row so the card still reads as a
            // real surface even with no workspace files.
            vec![mru_row(
                cx,
                theme,
                ("mru-recent-empty", 0),
                "0",
                render_file_icon("README.md", 16.0, false, theme),
                "--",
                "",
                move |_, _| {},
            )]
        } else {
            files
                .into_iter()
                .enumerate()
                .map(|(i, path)| {
                    let label = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("file")
                        .to_string();
                    // Numeric shortcut chip 1..8.
                    let keycap = format!("{}", i + 1);
                    let rel = path
                        .strip_prefix(
                            workspace
                                .root_dir
                                .as_deref()
                                .unwrap_or(std::path::Path::new("")),
                        )
                        .ok()
                        .and_then(|p| p.to_str())
                        .unwrap_or("")
                        .to_string();
                    // Parent directory only when the file lives inside a
                    // subdirectory — never repeated for a root-level file.
                    let parent_dir = std::path::Path::new(&rel)
                        .parent()
                        .and_then(|p| p.to_str())
                        .unwrap_or("");
                    let path_clone = path.clone();
                    mru_row(
                        cx,
                        theme,
                        ("mru-recent", i),
                        &keycap,
                        render_file_icon(path.to_str().unwrap_or("file"), 16.0, false, theme),
                        &label,
                        parent_dir,
                        move |this, cx| {
                            // Open the row's actual path, not an index into a
                            // differently-ordered list.
                            this.session.workspace.home_screen = false;
                            this.open_file(path_clone.clone(), cx);
                        },
                    )
                })
                .collect()
        })
}
// A single recent file row: 34px height, icon + filename + parent dir + keycap chip.
#[allow(clippy::too_many_arguments)]
pub fn mru_row<F>(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    id: (&'static str, usize),
    keycap: &str,
    icon: impl gpui::IntoElement,
    label: &str,
    parent_dir: &str,
    on_activate: F,
) -> gpui::Stateful<Div>
where
    F: Fn(&mut EditorView, &mut gpui::Context<EditorView>) + 'static,
{
    let mut left = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .min_w_0()
        .flex_1()
        .child(icon)
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .font_weight(FontWeight::MEDIUM)
                .child(label.to_string()),
        );

    // Parent directory (only for files inside a subdirectory), rendered in
    // muted text. flex_1 + min_w_0 + ellipsis so long paths truncate cleanly
    // instead of pushing the keycap off the row. Never repeated for a
    // root-level file.
    if !parent_dir.is_empty() {
        left = left.child(
            div()
                .ml(px(8.0))
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_right()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(parent_dir.to_string()),
        );
    }

    let mut row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .px(px(10.0))
        .h(px(34.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .rounded_none()
        .cursor_pointer()
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
        .child(left)
        .child(
            // 20×20 keycap badge for digit shortcuts 1..8, matching the left
            // column's shortcut aesthetic: recessed fill (#10131B on dark,
            // contrasting cleanly against bg_panel #1B202C), hairline border,
            // crisp rounded corners, centered mono text.
            div()
                .w(px(20.0))
                .h(px(20.0))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .ml(px(10.0))
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .font_family(theme.code_font.clone())
                .child(keycap.to_string()),
        );

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        on_activate(this, cx);
        cx.notify();
    };
    row.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    // `.id()` widens the element to `Stateful<Div>`, which is the return type.
    row.id(id)
}
// Collect all file paths under a file tree entry (recursive).
pub(crate) fn collect_files(entry: &meow_engine::workspace::FileEntry) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if !entry.is_dir {
        out.push(entry.path.clone());
    }
    for child in &entry.children {
        out.extend(collect_files(child));
    }
    out
}
