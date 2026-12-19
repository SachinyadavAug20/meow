//! Explorer row rendering — kept separate from `sidebar.rs` to stay under the
//! 300 LOC cap.
use crate::icons::{chevron_down, chevron_right, render_file_icon, render_folder_icon};
use crate::theme::Theme;
use crate::tokens::SIDEBAR_W;
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px,
};
use meow_engine::explorer::ExplorerItem;
use meow_engine::git_status::{GitFileState, GitStatus};
pub const ROW_HEIGHT: f32 = 28.0;
/// Deterministic UTF-8-safe truncation for explorer labels.
///
/// Computes available pixel width after accounting for chevron, icon, gaps,
/// padding, and git badge, then derives max char count so nested filenames end
/// with `…` and never hard-clip against the sidebar border.
pub fn truncate_explorer_label(name: &str, depth: usize, has_git_badge: bool) -> String {
    let indent_px = 8.0 + depth as f32 * 16.0;
    let chevron_px = 14.0;
    let icon_px = 16.0;
    let gaps_px = 12.0;
    let right_pad_px = 12.0;
    let git_badge_px = if has_git_badge { 20.0 } else { 0.0 };
    let avail_px =
        SIDEBAR_W - indent_px - chevron_px - icon_px - gaps_px - right_pad_px - git_badge_px;
    let max_chars = (avail_px / 7.4).floor().max(6.0) as usize;
    if name.chars().count() > max_chars {
        let keep = max_chars.saturating_sub(1);
        name.chars().take(keep).collect::<String>() + "…"
    } else {
        name.to_string()
    }
}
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
        // `.relative()` so absolute-positioned indent guide lines position
        // within this row's bounds.
        .relative()
        .h(px(26.0))
        .flex_shrink_0()
        .pr(px(10.0))
        // Depth-based indent INSIDE the row (padding, not margin): the row's
        // background/hover always spans the full sidebar width, and `w_full`
        // can never overflow the container the way `ml(depth*16)` did.
        .pl(px(8.0 + depth as f32 * 16.0))
        .py(px(1.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .cursor_pointer()
        .rounded_none()
        .text_sm()
        .text_color(gpui::rgb(color))
        // Reserve the 2px selection bar on EVERY row (transparent) so rows
        // never shift horizontally when they become active.
        .border_l_2()
        .border_color(gpui::transparent_black())
        .bg(gpui::transparent_black())
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    // Crisp 1px vertical indent guides: one full-height line per ancestor
    // depth, painted with theme.border_subtle at full opacity so the tree
    // hierarchy reads cleanly in both dark and light themes.
    for d in 0..depth {
        let c = theme.border_subtle;
        let rgba = gpui::Rgba {
            r: ((c >> 16) & 0xff) as f32 / 255.0,
            g: ((c >> 8) & 0xff) as f32 / 255.0,
            b: (c & 0xff) as f32 / 255.0,
            a: 1.0,
        };
        el = el.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(1.0))
                .left(px(8.0 + d as f32 * 16.0 + 6.0))
                .bg(Background::from(rgba)),
        );
    }
    // The filename label, protected so long names (e.g. `home_screen_rows.rs`)
    // never touch the right divider border: they truncate with ellipsis instead.
    // Built as a closure (not a value) because `Div` is not `Clone` and the
    // label is used in both the directory and file branches.
    let name_label = || {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .overflow_x_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .pr(px(8.0))
            .child(truncate_explorer_label(
                &item.name,
                depth,
                git_state.is_some(),
            ))
    };
    // Folder icon (open when expanded) + chevron twistie, or file SVG icon.
    // On dark selected rows (bg #242B3B), icons use `selected = false` so they
    // stay visible (mint/accent) rather than being painted dark ink #10131B
    // which would be nearly invisible on the dark background. `selected = true`
    // dark ink is reserved strictly for bright Meow Mint pill backgrounds like
    // Command Palette, Fuzzy Finder, and Theme Picker.
    if is_dir {
        let twistie = if item.expanded {
            chevron_down(12.0, theme.row_folder)
        } else {
            chevron_right(12.0, theme.row_folder)
        };
        let folder_name = item.path.to_str().map(|s| s as &str).unwrap_or("folder");
        el = el
            .child(twistie.flex_shrink_0())
            .child(
                render_folder_icon(folder_name, item.expanded, 15.0, false, theme).flex_shrink_0(),
            )
            // Folder labels shrink and ellipsize like file labels: the
            // wrapper itself must be the flex item (`flex_1`/`min_w_0`), not a
            // fixed-width div around a shrinkable one.
            .child(name_label().font_weight(FontWeight::MEDIUM));
    } else {
        let name = item.path.to_str().unwrap_or("file");
        el = el
            .child(render_file_icon(name, 15.0, false, theme).flex_shrink_0())
            .child(name_label());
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
                .flex_shrink_0()
                .ml(px(6.0))
                .text_size(px(9.0))
                .text_color(gpui::rgb(badge_color))
                .font_weight(FontWeight::BOLD)
                .child(badge_text.to_string()),
        );
    }
    if is_sel {
        el = el.bg(Background::from(gpui::rgb(theme.bg_active)));
    } else if is_active {
        // Highlight the file that's currently open in the editor with a soft
        // bg_active surface, a crisp 2px left accent bar, and brighter
        // font-medium text so you can see where you are in the tree at a
        // glance. The bar's width was already reserved transparently in the
        // base style, so only the COLOR changes here — no layout shift.
        el = el
            .bg(Background::from(gpui::rgb(theme.bg_active)))
            .border_color(gpui::rgb(theme.accent))
            .font_weight(FontWeight::MEDIUM)
            .text_color(gpui::rgb(theme.fg_primary));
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
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.error))
                .child(" D"),
        );
    }
    el
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncate_explorer_label_keeps_short_names_untouched() {
        let result = truncate_explorer_label("foo.rs", 0, false);
        assert_eq!(result, "foo.rs");
    }
    #[test]
    fn truncate_explorer_label_truncates_long_nested_names_with_ellipsis() {
        let result = truncate_explorer_label("canvas_cursor_paint.rs", 3, false);
        assert!(result.ends_with("…"), "should end with ellipsis: {result}");
        assert!(
            result.len() < "canvas_cursor_paint.rs".len(),
            "should be shorter: {result}"
        );
    }
    #[test]
    fn truncate_explorer_label_respects_utf8_boundaries() {
        let name = "❤️🦀rust_file.rs";
        let result = truncate_explorer_label(name, 0, false);
        if result.len() < name.len() {
            assert!(result.ends_with("…"), "should end with ellipsis: {result}");
        }
    }
    #[test]
    fn truncate_explorer_label_git_badge_reduces_width() {
        let name = "a_very_long_filename_that_needs_truncation.rs";
        let without_badge = truncate_explorer_label(name, 2, false);
        let with_badge = truncate_explorer_label(name, 2, true);
        assert!(
            with_badge.len() <= without_badge.len(),
            "git badge should reduce available width: {with_badge} vs {without_badge}"
        );
    }
}
