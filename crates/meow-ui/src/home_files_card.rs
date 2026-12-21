use crate::icons::render_file_icon;
use crate::theme::Theme;
use crate::tokens::{ICON_MD, KEYCAP_FONT, KEYCAP_H, OVERLAY_ROW_H, TEXT_CHROME};
use crate::view::EditorView;
use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, Window,
    div, px,
};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Recent / project files card: up to 8 files, 34px rows.
pub fn recent_files_card(
    workspace: &meow_engine::workspace::Workspace,
    recent: &[PathBuf],
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let files = crate::home_files::home_file_entries(workspace, recent);
    let root = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));
    recent_files_card_with_entries(
        workspace,
        &files,
        cx,
        theme,
        &HashSet::new(),
        move |path: &Path| path.parent() == Some(root),
    )
}

/// Recent / project files card with pre-computed entries and duplicate-name
/// disambiguation. When `dup_names` contains a file's basename and `is_root`
/// returns true, the row shows `./` in muted text before the name so
/// root-level entries with colliding names never look like duplicates.
pub fn recent_files_card_with_entries(
    workspace: &meow_engine::workspace::Workspace,
    entries: &[PathBuf],
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _dup_names: &HashSet<&str>,
    is_root: impl Fn(&std::path::Path) -> bool,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .children(if entries.is_empty() {
            // Empty state: a single subtle row so the card still reads as a
            // real surface even with no workspace files.
            vec![mru_row(
                cx,
                theme,
                ("mru-recent-empty", 0),
                "0",
                render_file_icon("README.md", ICON_MD, false, theme),
                "--",
                "",
                move |_, _| {},
                false,
            )]
        } else {
            entries
                .iter()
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
                    let show_dot_slash = is_root(path);
                    let path_clone = path.clone();
                    mru_row(
                        cx,
                        theme,
                        ("mru-recent", i),
                        &keycap,
                        render_file_icon(path.to_str().unwrap_or("file"), ICON_MD, false, theme),
                        &label,
                        parent_dir,
                        move |this, cx| {
                            // Open the row's actual path, not an index into a
                            // differently-ordered list.
                            this.session.workspace.home_screen = false;
                            this.open_file(path_clone.clone(), cx);
                        },
                        show_dot_slash,
                    )
                })
                .collect()
        })
}

/// A single recent file row: 34px height, icon + filename + parent dir + keycap chip.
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
    show_dot_slash: bool,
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
        .child(
            div()
                .w(px(ICON_MD))
                .h(px(ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(icon),
        )
        .child(
            div()
                .flex()
                .items_center()
                // Root-level files show "./" in muted before the name so they
                // never look like duplicate bare filenames.
                .when(show_dot_slash, |this| {
                    this.child(
                        div()
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(theme.fg_muted))
                            .child("./"),
                    )
                })
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .font_weight(FontWeight::MEDIUM)
                        .child(label.to_string()),
                ),
        );

    // Parent directory (only for files inside a subdirectory), rendered in
    // muted text. Root-level files render `"./"` in the muted path column so
    // they never read as blank. `flex_1 + min_w_0 + ellipsis` keeps long paths
    // from pushing the keycap off the row.
    let path_display = if parent_dir.is_empty() || parent_dir == "." {
        "./"
    } else {
        parent_dir
    };
    left = left.child(
        div()
            .ml(px(8.0))
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_right()
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_muted))
            .pr(px(12.0))
            .child(path_display.to_string()),
    );

    let mut row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .px(px(10.0))
        .h(px(OVERLAY_ROW_H))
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
                .w(px(KEYCAP_H))
                .h(px(KEYCAP_H))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .ml(px(10.0))
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(KEYCAP_FONT))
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
