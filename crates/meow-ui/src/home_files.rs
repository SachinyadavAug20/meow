use gpui::{
    Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, Window, div, px,
};
use meow_engine::workspace::Workspace;

use crate::icons::file_icon;
use crate::theme::Theme;
use crate::view::EditorView;

/// "Workspace Files" section header.
pub fn recent_files_header(theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(8.0))
        .py(px(6.0))
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.foreground))
        .font_weight(FontWeight::BOLD)
        .child("Workspace Files")
}

/// Recent / project files card: up to 8 files, crisp 30px rows.
pub fn recent_files_card(
    workspace: &Workspace,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let mut files: Vec<_> = workspace.file_tree.iter().flat_map(collect_files).collect();
    files.sort();
    files.dedup();
    let files: Vec<_> = files.into_iter().take(8).collect();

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
                "--",
                file_icon(std::path::Path::new("README.md"), 16.0),
                "No workspace files",
                "Open a folder to see recent files here",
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
                    // Quiet shortcut digit `1`..`8` (no clunky brackets).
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
                    // Only show the parent directory when the file lives inside
                    // a subdirectory — never repeat the filename (`AGENTS.md
                    // AGENTS.md` for a root-level file).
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
                        file_icon(&path, 16.0),
                        &label,
                        parent_dir,
                        move |this, cx| {
                            this.open_mru_file(i, cx);
                            let _ = path_clone;
                        },
                    )
                })
                .collect()
        })
}

/// A single recent file row: icon + filename + optional parent directory +
/// quiet right-edge keycap shortcut.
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
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.foreground))
                .min_w_0()
                .child(label.to_string()),
        );

    // Parent directory (only for files inside a subdirectory), right-aligned.
    // Never repeated for a root-level file (which would duplicate the name).
    if !parent_dir.is_empty() {
        left = left.child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .min_w_0()
                .child(parent_dir.to_string()),
        );
    }

    let mut row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .px(px(12.0))
        .h(px(34.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .rounded(gpui::px(6.0))
        .cursor_pointer()
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
        .child(left)
        .child(
            // Quiet muted mono shortcut badge on the right edge.
            div()
                .flex_shrink_0()
                .ml(px(12.0))
                .px(px(6.0))
                .py(px(2.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_hover)))
                .rounded(gpui::px(4.0))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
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

/// Collect all file paths under a file tree entry (recursive).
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
