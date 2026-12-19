//! Explorer row rendering — kept separate from `sidebar.rs` to stay under the
//! 300 LOC cap. All geometry comes from [`crate::sidebar_row_geom`].

use crate::icons::{chevron_down_icon, chevron_right_icon, render_file_icon, render_folder_icon};
use crate::sidebar_row_geom::{
    ROW_HEIGHT, indent_guide_x, indent_padding, truncate_explorer_label,
};
use crate::theme::Theme;
use crate::tokens::{
    EXPLORER_CHEVRON_W, EXPLORER_GIT_COL_W, EXPLORER_ICON_GAP, EXPLORER_ROW_PAD_R, ICON_TREE,
    TEXT_CHROME, TEXT_MICRO, TEXT_UI,
};
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px,
};
use meow_engine::explorer::ExplorerItem;
use meow_engine::git_status::{GitFileState, GitStatus};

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
        .w_full()
        .min_w_0()
        // `.overflow_hidden()` is mandatory so long filenames hard-clip with
        // ellipsis instead of pushing the row wider than the sidebar.
        .overflow_hidden()
        // `.relative()` so absolute-positioned indent guide lines and the
        // selection stripe position within this row's bounds.
        .relative()
        .h(px(ROW_HEIGHT))
        .flex_shrink_0()
        // Single right padding on the row container — reclaimed ~10px of
        // filename width so fewer explorer filenames truncate.
        .pr(px(EXPLORER_ROW_PAD_R))
        // Depth-based indent INSIDE the row (padding, not margin): the row's
        // background/hover always spans the full sidebar width, and `w_full`
        // can never overflow the container.
        .pl(px(indent_padding(depth)))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(EXPLORER_ICON_GAP))
        .cursor_pointer()
        .rounded_none()
        .text_size(px(TEXT_UI))
        .line_height(px(ROW_HEIGHT))
        .text_color(gpui::rgb(color))
        // Reserve the 2px selection stripe on EVERY row (transparent by
        // default) so rows never shift horizontally when they become active.
        // Painted absolutely — never layout-shifting `border_l_2()`.
        .bg(gpui::transparent_black())
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    // Crisp 1px vertical indent guides: one full-height line per ancestor
    // depth, painted with theme.border_subtle at reduced opacity so the tree
    // hierarchy reads cleanly in both dark and light themes. Guides stop at
    // chevron center x(d).
    for d in 0..depth {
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
    // The filename label, protected so long names never touch the right
    // divider border: they truncate with ellipsis instead.
    let name_label = || {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .overflow_x_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            // Single right padding lives on the row container, not here.
            .child(truncate_explorer_label(
                &item.name,
                depth,
                git_state.is_some(),
            ))
    };
    // Folder icon (open when expanded) + chevron twistie, or file SVG icon.
    // Icons are wrapped in fixed boxes so slightly narrower/wider SVG glyphs
    // (like `.h`, `.hs`, `.go`, `.dart`, `.nix`) share identical centers.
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
            // Folder labels shrink and ellipsize like file labels: the
            // wrapper itself must be the flex item (`flex_1`/`min_w_0`),
            // not a fixed-width div around a shrinkable one.
            .child(name_label().font_weight(FontWeight::MEDIUM));
    } else {
        // File row: fixed empty chevron spacer so file icons align in the
        // exact same column as folder icons at the same depth.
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
    // Git status badge: fixed-width right-aligned cell so right edges line up
    // in a dead-straight column regardless of badge letter width.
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
        // Highlight the file that's currently open in the editor with a soft
        // bg_active surface and a crisp 2px left accent bar. The bar's width
        // was already reserved transparently in the base style — here we
        // paint it absolutely so selecting a row NEVER shifts its chevron,
        // icon, guide, or filename right.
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
                .w_full()
                .px(px(10.0))
                .py(px(6.0))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.row_empty))
                .child("(empty folder)"),
        ];
    }
    items
        .iter()
        .enumerate()
        .map(|(i, _item)| {
            render_explorer_row_at(i, items, selected, active_path, git_status, theme, cx)
        })
        .collect()
}

/// Render a single explorer row at index `i` within `items`, suitable for use
/// with `gpui::uniform_list` where only visible rows are rendered per frame.
pub(super) fn render_explorer_row_at(
    i: usize,
    items: &[ExplorerItem],
    selected: usize,
    active_path: Option<&std::path::Path>,
    git_status: &GitStatus,
    theme: &Theme,
    cx: &mut Context<EditorView>,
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
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.error))
                .child(" D"),
        );
    }
    el
}
