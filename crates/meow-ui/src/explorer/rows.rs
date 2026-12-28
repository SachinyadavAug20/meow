//! Explorer tree row rendering with Git status decorations.

use crate::{
    icons::{chevron_down_icon, chevron_right_icon, render_file_icon, render_folder_icon},
    sidebar_row_geom::{ROW_HEIGHT, indent_guide_x, indent_padding},
    theme::Theme,
    tokens::{
        EXPLORER_CHEVRON_W, EXPLORER_GIT_COL_W, EXPLORER_ICON_GAP, EXPLORER_ROW_PAD_R, ICON_TREE,
        TEXT_CHROME, TEXT_MICRO, TEXT_UI,
    },
    view::EditorView,
};
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px,
};
use meow_engine::explorer::ExplorerItem;
use meow_engine::git_status::{GitFileState, GitStatus};

/// Render the filtered set of explorer tree rows.
///
/// `visible_indexes` (pre-computed by the caller via the engine filter) selects
/// which flattened `items` indexes to render. Each row is clickable (open /
/// toggle).
pub(crate) fn render_explorer_rows(
    theme: &Theme,
    cx: &mut Context<EditorView>,
    items: &[ExplorerItem],
    visible_indexes: &[usize],
    selected: usize,
    active_path: Option<&std::path::Path>,
    git_status: &GitStatus,
) -> Vec<Stateful<Div>> {
    if items.is_empty() {
        return vec![
            div()
                .id("tree-empty")
                .w_full()
                .px(px(10.0))
                .py(px(6.0))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.row_empty))
                .child("(empty folder)"),
        ];
    }

    visible_indexes
        .iter()
        .copied()
        .map(|i| render_explorer_row_at(theme, cx, items, i, selected, active_path, git_status))
        .collect()
}

/// Render a single explorer row at flattened index `i`.
fn render_explorer_row_at(
    theme: &Theme,
    cx: &mut Context<EditorView>,
    items: &[ExplorerItem],
    i: usize,
    selected: usize,
    active_path: Option<&std::path::Path>,
    git_status: &GitStatus,
) -> Stateful<Div> {
    let item = &items[i];
    let is_sel = i == selected;
    let is_active = active_path.map(|p| item.path == p).unwrap_or(false);
    let is_dir = item.is_dir;
    let git_state = git_status.state_for(&item.path);
    let is_dirty = matches!(
        git_state,
        Some(GitFileState::Modified | GitFileState::Untracked)
    );

    let mut el =
        row_base(theme, item, is_sel, is_active, is_dir, git_state, is_dirty).id(("tree-row", i));

    let path = item.path.clone();
    let is_dir_flag = is_dir;

    el.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            if is_dir_flag {
                if let Some(e) = this.session.explorer.as_mut() {
                    e.selected = i;
                    e.toggle_dir();
                }
            } else {
                this.open_file(path.clone(), cx);
            }
        }));

    el
}

/// Shared base row style: indent, icon, chevron, filename, git badge.
fn row_base(
    theme: &Theme,
    item: &ExplorerItem,
    is_sel: bool,
    is_active: bool,
    is_dir: bool,
    git_state: Option<GitFileState>,
    is_dirty: bool,
) -> Div {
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
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .relative()
        .h(px(ROW_HEIGHT))
        .flex_shrink_0()
        .pr(px(EXPLORER_ROW_PAD_R))
        .pl(px(indent_padding(item.depth)))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(EXPLORER_ICON_GAP))
        .cursor_pointer()
        .rounded_none()
        .text_size(px(TEXT_UI))
        .line_height(px(ROW_HEIGHT))
        .text_color(gpui::rgb(color))
        .bg(gpui::transparent_black());

    // Indent guides.
    for d in 0..item.depth {
        let c = theme.border_subtle;
        let rgba = gpui::Rgba {
            r: ((c >> 16) & 0xff) as f32 / 255.0,
            g: ((c >> 8) & 0xff) as f32 / 255.0,
            b: (c & 0xff) as f32 / 255.0,
            a: 0.5,
        };
        el = el.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(1.0))
                .left(px(indent_guide_x(d)))
                .bg(Background::from(rgba)),
        );
    }

    let name_label = || {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .overflow_x_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(item.name.clone())
    };

    if is_dir {
        let twistie = if item.expanded {
            chevron_down_icon(EXPLORER_CHEVRON_W, theme.row_folder)
        } else {
            chevron_right_icon(EXPLORER_CHEVRON_W, theme.row_folder)
        };
        let folder_name = item.path.to_str().map(|s| s as &str).unwrap_or("folder");
        el = el
            .child(
                div()
                    .w(px(EXPLORER_CHEVRON_W))
                    .h(px(EXPLORER_CHEVRON_W))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(twistie),
            )
            .child(
                div()
                    .w(px(ICON_TREE))
                    .h(px(ICON_TREE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(render_folder_icon(
                        folder_name,
                        item.expanded,
                        ICON_TREE,
                        false,
                        theme,
                    )),
            )
            .child(name_label().font_weight(FontWeight::MEDIUM));
    } else {
        let name = item.path.to_str().unwrap_or("file");
        el = el
            .child(
                div()
                    .w(px(EXPLORER_CHEVRON_W))
                    .h(px(EXPLORER_CHEVRON_W))
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .w(px(ICON_TREE))
                    .h(px(ICON_TREE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(render_file_icon(name, ICON_TREE, false, theme)),
            )
            .child(name_label());
    }

    // Git status badge, right-aligned.
    if let Some(state) = git_state {
        let (badge_text, badge_color) = match state {
            GitFileState::Modified => ("M", theme.warning),
            GitFileState::Untracked => ("U", theme.success),
            GitFileState::Added => ("A", theme.accent),
            GitFileState::Deleted => ("D", theme.error),
        };
        el = el.child(
            div()
                .w(px(EXPLORER_GIT_COL_W))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .ml(px(4.0))
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(badge_color))
                .font_weight(FontWeight::BOLD)
                .child(badge_text.to_string()),
        );
    }

    if is_sel {
        el = el.bg(Background::from(gpui::rgb(theme.bg_active)));
    } else if is_active {
        el = el
            .bg(Background::from(gpui::rgb(theme.bg_active)))
            .font_weight(FontWeight::MEDIUM)
            .text_color(gpui::rgb(theme.fg_primary))
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .w(px(2.0))
                    .bg(Background::from(gpui::rgb(theme.accent))),
            );
    }
    el
}
