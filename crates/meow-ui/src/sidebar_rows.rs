//! Explorer row rendering — kept separate from `sidebar.rs` to stay under the
//! 300 LOC cap.

use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px,
};

use crate::icons::{IconKind, file_icon, icon};
use crate::theme::Theme;
use crate::view::EditorView;

use meow_engine::explorer::ExplorerItem;
use meow_engine::git_status::{GitFileState, GitStatus};

pub const ROW_HEIGHT: f32 = 28.0;

fn row_base(
    item: &ExplorerItem,
    is_sel: bool,
    is_active: bool,
    depth: usize,
    theme: &Theme,
    git_state: Option<GitFileState>,
    is_dirty: bool,
) -> Div {
    let is_dir = item.is_dir;
    let color = if is_active {
        theme.row_active
    } else if is_dir {
        if is_dirty {
            theme.warning
        } else {
            theme.row_folder
        }
    } else {
        theme.row_file
    };

    let mut el = div()
        .h(px(ROW_HEIGHT))
        .mx(px(6.0))
        .px(px(10.0))
        .py(px(2.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .cursor_pointer()
        .rounded(gpui::px(6.0))
        .text_sm()
        .text_color(gpui::rgb(color))
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_elevated))));

    // Indent guide lines: vertical 1px lines for each ancestor depth.
    for _ in 0..depth {
        el = el.child(
            div()
                .w(px(1.0))
                .h(px(12.0))
                .bg(Background::from(gpui::rgb(theme.border_subtle)))
                .mr(px(2.0)),
        );
    }

    // Folder icon (open when expanded) + chevron twistie, or file SVG icon.
    if is_dir {
        let folder_kind = if item.expanded {
            IconKind::FolderOpen
        } else {
            IconKind::Folder
        };
        let twistie = if item.expanded {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        };
        el = el
            .child(icon(twistie, 12.0, theme.row_folder).flex_shrink_0())
            .child(icon(folder_kind, 15.0, theme.row_folder).flex_shrink_0())
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(item.name.clone()),
            );
    } else {
        el = el
            .child(file_icon(&item.path, 15.0).flex_shrink_0())
            .child(item.name.clone());
    }

    // Git status badge: M / U / D.
    if let Some(state) = git_state {
        let (badge_text, badge_color) = match state {
            GitFileState::Modified => ("M", theme.warning),
            GitFileState::Untracked => ("U", theme.success),
            GitFileState::Added => ("A", theme.accent),
            GitFileState::Deleted => ("D", theme.error),
        };
        el = el.child(
            div()
                .text_size(px(9.0))
                .text_color(gpui::rgb(badge_color))
                .font_weight(FontWeight::BOLD)
                .child(badge_text.to_string()),
        );
    }

    if is_sel {
        el = el.bg(Background::from(gpui::rgb(theme.row_selected_bg)));
    } else if is_active {
        // Highlight the file that's currently open in the editor with a soft
        // accent left bar + bolder text so you can see where you are in the
        // tree at a glance.
        el = el
            .border_l_2()
            .border_color(gpui::rgb(theme.accent))
            .font_weight(FontWeight::BOLD);
    }
    el
}

pub fn render_explorer_items(
    items: &[ExplorerItem],
    selected: usize,
    active_path: Option<&std::path::Path>,
    git_status: &GitStatus,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Vec<Stateful<Div>> {
    if items.is_empty() {
        return vec![
            div()
                .id("tree-empty")
                .px(px(10.0))
                .py(px(6.0))
                .text_xs()
                .text_color(gpui::rgb(theme.row_empty))
                .child("(empty folder)"),
        ];
    }

    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_sel = i == selected;
            let is_active = active_path.map(|p| item.path == p).unwrap_or(false);
            let is_dir = item.is_dir;
            let git_state = git_status.state_for(&item.path);
            let is_dirty = matches!(
                git_state,
                Some(GitFileState::Modified | GitFileState::Untracked)
            );
            let deleted = matches!(git_state, Some(GitFileState::Deleted));

            let mut el = row_base(
                item, is_sel, is_active, item.depth, theme, git_state, is_dirty,
            )
            .id(("tree-row", i));
            let path = item.path.clone();
            el.interactivity()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if is_dir {
                        this.explorer_select(i, cx);
                        this.explorer_toggle_dir(cx);
                    } else {
                        this.open_file(path.clone(), cx);
                    }
                }));
            if deleted {
                el = el.child(
                    div()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.error))
                        .child(" D"),
                );
            }
            el
        })
        .collect()
}
