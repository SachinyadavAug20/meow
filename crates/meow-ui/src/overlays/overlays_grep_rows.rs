//! Live Grep result rows — split out of `overlays_grep.rs` to keep both files
//! well under the 300 LOC cap.
//!
//! Each row is a single compact line in three strictly separated columns:
//!
//! ```text
//! [12px icon] [matched snippet …]  [config.rs:36]
//!               flex_1, ellipsis      max 140px, ellipsis
//! ```
//
//! The snippet and the path can never collide: the snippet is the only
//! flexible child, the path is capped, and the row itself clips. The full
//! workspace-relative path is shown in the preview pane header instead of the
//! row, so nothing is lost.

use gpui::{
    Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Stateful, Styled, div, px,
};
use meow_engine::grep::{GrepMatch, LiveGrep};

use crate::icons::render_file_icon;
use crate::modal_row::modal_row;
use crate::overlays::overlays_grep_snippet::render_snippet;
use crate::theme::Theme;
use crate::tokens::{ICON_MD, MODAL_ROW_H, SPACE_MD, SPACE_XS};
use crate::view::EditorView;

/// Maximum number of grep result rows rendered at once.
const VISIBLE_ROWS: usize = 18;

/// Render the left-pane result rows for the Live Grep modal.
pub(crate) fn build_rows(
    grep: &LiveGrep,
    root_dir: &std::path::Path,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Vec<Stateful<Div>> {
    grep.matches
        .iter()
        .enumerate()
        .take(VISIBLE_ROWS)
        .map(|(i, m)| build_row(grep, i, m, root_dir, theme, cx))
        .collect()
}

fn build_row(
    grep: &LiveGrep,
    i: usize,
    m: &GrepMatch,
    root_dir: &std::path::Path,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Stateful<Div> {
    let is_sel = i == grep.selected;
    let ink = theme.accent_fg();
    let rel = rel_path(m, root_dir);
    let label = path_label(&rel, m.line_num + 1);

    // 14px file icon: `selected` tints it `accent_fg`, so it reads as crisp
    // ink on the solid accent pill instead of disappearing into it. Wrapped in
    // a fixed centered box so all row icons share identical centers.
    let icon = render_file_icon(m.path.to_str().unwrap_or("file"), ICON_MD, is_sel, theme);

    let el = modal_row(theme, is_sel)
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        // Uniform modal row height (30px) with 12px padding and 8px column gap.
        .h(px(MODAL_ROW_H))
        .min_h(px(MODAL_ROW_H))
        .gap(px(SPACE_MD))
        .text_xs()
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
        .child(render_snippet(&m.line, &m.match_range, theme, is_sel))
        .child(
            div()
                .flex_shrink_0()
                .max_w(px(140.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(11.0))
                .font_weight(if is_sel {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(gpui::rgb(if is_sel { ink } else { theme.fg_secondary }))
                .child(label),
        );

    let path = m.path.clone();
    let line = m.line_num;
    let col = m.col;
    el.id(("grep-row", i)).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, _, _, cx| {
            this.open_file_at(path.clone(), line, col, cx);
            cx.stop_propagation();
        }),
    )
}

/// Right-column label: `basename:line` (e.g. `config.rs:36`). The full
/// relative path lives in the preview pane header, so the row never repeats
/// it and never runs out of room.
pub(crate) fn path_label(rel: &str, line_one_based: usize) -> String {
    let base = std::path::Path::new(rel)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| rel.to_string());
    format!("{base}:{line_one_based}")
}

/// Workspace-relative path of a match, falling back to the full path.
pub(crate) fn rel_path(m: &GrepMatch, root_dir: &std::path::Path) -> String {
    m.path
        .strip_prefix(root_dir)
        .ok()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| m.path.to_string_lossy().to_string())
}
