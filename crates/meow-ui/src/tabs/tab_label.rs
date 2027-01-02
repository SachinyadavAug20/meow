//! Per-tab rendering: the `render_tab` helper and its layout contract.
//!
//! Layout: `[14px file_icon] [gap 6px] [filename] [gap 8px] [18×18 right slot:
//! dirty dot or close ×]`, left-aligned with `px(CELL_PAD_X)` horizontal
//! padding and `h_full()` height.
//!
//! The active tab gets a crisp 2px `theme.accent` bar painted *absolutely* on
//! its top edge (so it never shifts the tab's content) plus its bottom border
//! is suppressed so it connects seamlessly to the editor below.

use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px,
};

use crate::icons::{book_open_icon, render_file_icon};
use crate::tabs::tab_bar_right_slot::{render_close_right_slot, render_dirty_right_slot};
use crate::theme::Theme;
use crate::tokens::{CELL_PAD_X, ICON_MD, TEXT_MICRO, TEXT_UI};
use crate::view::EditorView;

use meow_engine::git_status::GitFileState;

/// Style a single buffer tab.
///
/// The active tab gets a crisp 2px `theme.accent` bar painted *absolutely* on
/// its top edge (so it never shifts the tab's content) plus its bottom border
/// is suppressed so it connects seamlessly to the editor below.
///
/// The ✕ button carries its own id and click handler so it closes *this* tab
/// (`idx`) instead of falling through to the tab-switch handler.
#[allow(clippy::too_many_arguments)]
pub fn render_tab(
    label: &str,
    disambiguation: Option<&str>,
    path: Option<&std::path::Path>,
    active: bool,
    dirty: bool,
    pinned: bool,
    theme: &Theme,
    git_state: Option<GitFileState>,
    idx: usize,
    cx: &mut Context<EditorView>,
) -> Div {
    let mut tab = div()
        .h_full()
        // Asymmetric horizontal padding: the close × has 4px of internal
        // whitespace inside its 18×18 slot, so use 6px right padding (not 10px)
        // so visual left air == visual right air. Dirty dot is centered so it
        // keeps the full 10px.
        .pl(px(CELL_PAD_X))
        .pr(if dirty { px(CELL_PAD_X) } else { px(6.0) })
        .gap(px(6.0))
        .flex()
        .items_center()
        .flex_shrink_0()
        // Every tab gets a crisp 1px right hairline so adjacent tabs are
        // always separated by a uniform border, active or not.
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_UI))
        .cursor_pointer(); // tabs are clickable (switch / close / context menu)

    if active {
        tab = tab
            .relative()
            .bg(Background::from(gpui::rgb(theme.bg_editor)))
            .text_color(gpui::rgb(theme.fg_primary))
            // Crisp 2px indicator painted over the top edge — absolute, so the
            // filename/icon row stays vertically aligned with inactive tabs.
            .child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .h(px(2.0))
                    .bg(Background::from(gpui::rgb(theme.accent))),
            )
            // Suppress the bottom border on the active tab so it connects
            // seamlessly to the editor below (bottom border handled by tab bar
            // container's border_b_1).
            .border_b_1()
            .border_color(gpui::rgb(theme.bg_editor));
    } else {
        tab = tab
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .text_color(gpui::rgb(theme.fg_secondary))
            .hover(|s| {
                s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                    .text_color(gpui::rgb(theme.fg_primary))
            });
    }

    // Pin indicator: pinned tabs show a small dimmed pin mark before the icon.
    if pinned {
        tab = tab.child(
            div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_muted))
                .mr(px(4.0))
                .child(""),
        );
    }

    // 14px SVG file icon.
    if label == "Tutor" {
        tab = tab.child(
            div()
                .w(px(ICON_MD))
                .h(px(ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(book_open_icon(ICON_MD, theme.accent)),
        );
    } else if let Some(p) = path {
        let name = p.to_str().unwrap_or("file");
        tab = tab.child(
            div()
                .w(px(ICON_MD))
                .h(px(ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(render_file_icon(name, ICON_MD, false, theme)),
        );
    }

    // Filename label: wraps with ellipsis so long filenames don't push the
    // close button off the tab on narrow windows.
    tab = tab.child(
        div()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_color(gpui::rgb(theme.fg_primary))
            .child(label.to_string()),
    );

    // Disambiguation: dimmed shortest unique parent path for duplicate
    // basenames (e.g. `mod.rs  view_split/`).
    if let Some(d) = disambiguation {
        tab = tab.child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_muted))
                .ml(px(6.0))
                .child(format!("  {d}")),
        );
    }

    // Git status badge: M / U / D at TEXT_MICRO size.
    if let Some(state) = git_state {
        let (badge_text, badge_color) = match state {
            GitFileState::Modified => ("M", theme.warning),
            GitFileState::Untracked => ("U", theme.success),
            GitFileState::Added => ("A", theme.accent),
            GitFileState::Deleted => ("D", theme.error),
        };
        tab = tab.child(
            div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(badge_color))
                .font_weight(FontWeight::BOLD)
                .ml(px(4.0))
                .child(badge_text.to_string()),
        );
    }

    // Right slot: dirty dot or close × in a fixed 18×18 slot so tab widths
    // never shift when a file goes dirty/clean. The whole slot is clickable
    // to close the tab; on hover the dirty dot swaps to a × close button.
    let right_slot = if dirty {
        render_dirty_right_slot(idx, theme, cx)
    } else {
        render_close_right_slot(idx, theme, cx)
    };
    tab = tab.child(right_slot);
    tab
}
