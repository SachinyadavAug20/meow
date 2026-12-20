//! Sidebar row geometry — single source of truth for explorer tree row
//! layout so folder icons, file icons, indent guides, and labels all align
//! in razor-straight vertical columns per depth level.
//!
//! All measurements come from [`crate::tokens`].

use crate::tokens::{
    EXPLORER_BASE_PAD_L, EXPLORER_CHEVRON_W, EXPLORER_GIT_COL_W, EXPLORER_ICON_GAP,
    EXPLORER_INDENT_STEP, EXPLORER_ROW_H, EXPLORER_ROW_PAD_R, ICON_TREE, SIDEBAR_W,
};

/// Height of every explorer row — used for both rendering AND
/// scroll/virtualization math to eliminate 2px-per-row drift.
pub const ROW_HEIGHT: f32 = EXPLORER_ROW_H;

/// Compute the X position of the indent guide for depth `d`, measured from
/// `x = 0` of the row:
///
/// ```text
/// guide_x(d) = EXPLORER_BASE_PAD_L + d * EXPLORER_INDENT_STEP + EXPLORER_CHEVRON_W / 2
/// ```
///
/// e.g. d=0 → 8 + 0 + 6 = 14, d=1 → 8 + 16 + 6 = 30, etc.
pub fn indent_guide_x(depth: usize) -> f32 {
    EXPLORER_BASE_PAD_L + depth as f32 * EXPLORER_INDENT_STEP + EXPLORER_CHEVRON_W * 0.5
}

/// Compute the X position of the icon column for depth `d`:
///
/// ```text
/// icon_x(d) = EXPLORER_BASE_PAD_L + d * EXPLORER_INDENT_STEP + EXPLORER_CHEVRON_W
/// ```
///
/// Both folder icons and file icons (with the file-row chevron spacer) start
/// at this X, so they form one straight vertical column per depth.
pub fn icon_x(depth: usize) -> f32 {
    EXPLORER_BASE_PAD_L + depth as f32 * EXPLORER_INDENT_STEP + EXPLORER_CHEVRON_W
}

/// Left padding (indent) applied inside the row for depth `d`.
pub fn indent_padding(depth: usize) -> f32 {
    EXPLORER_BASE_PAD_L + depth as f32 * EXPLORER_INDENT_STEP
}

/// Available pixel width for the filename label after accounting for indent,
/// chevron, icon, gaps, padding, and optional git badge.
pub fn label_avail_px(depth: usize, has_git_badge: bool) -> f32 {
    let indent_px = indent_padding(depth);
    let chevron_px = EXPLORER_CHEVRON_W;
    let icon_px = ICON_TREE;
    let gaps_px = EXPLORER_ICON_GAP * 2.0; // chevron→icon + icon→label
    let right_pad_px = EXPLORER_ROW_PAD_R;
    let git_badge_px = if has_git_badge {
        EXPLORER_GIT_COL_W + 4.0
    } else {
        0.0
    };
    SIDEBAR_W - indent_px - chevron_px - icon_px - gaps_px - right_pad_px - git_badge_px
}

/// Deterministic UTF-8-safe truncation for explorer labels.
///
/// Computes available pixel width after accounting for chevron, icon, gaps,
/// padding, and git badge, then derives max char count so nested filenames end
/// with `…` and never hard-clip against the sidebar border.
pub fn truncate_explorer_label(name: &str, depth: usize, has_git_badge: bool) -> String {
    let avail_px = label_avail_px(depth, has_git_badge);
    let max_chars = (avail_px / 7.0).floor().max(6.0) as usize;
    if name.chars().count() > max_chars {
        let keep = max_chars.saturating_sub(1);
        name.chars().take(keep).collect::<String>() + "…"
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_height_matches_tokens() {
        assert_eq!(ROW_HEIGHT, crate::tokens::EXPLORER_ROW_H);
        assert_eq!(ROW_HEIGHT, 26.0);
    }

    #[test]
    fn folder_and_file_icon_x_align_at_every_depth() {
        // Folder icon x == file icon x (file row includes chevron spacer)
        // at every depth d = 0..8.
        for d in 0..8 {
            let folder_x = icon_x(d);
            // File row: indent + chevron spacer = same X as folder icon
            let file_x = indent_padding(d) + EXPLORER_CHEVRON_W;
            assert_eq!(
                folder_x, file_x,
                "depth {d}: folder icon x={folder_x} != file icon x={file_x}"
            );
        }
    }

    #[test]
    fn indent_guide_x_equals_chevron_center_x() {
        // Indent guide x(d) equals chevron center x(d) = base_pad + d*step + chevron_w/2.
        for d in 0..8 {
            let guide_x = indent_guide_x(d);
            let chevron_center_x =
                EXPLORER_BASE_PAD_L + d as f32 * EXPLORER_INDENT_STEP + EXPLORER_CHEVRON_W * 0.5;
            assert_eq!(
                guide_x, chevron_center_x,
                "depth {d}: guide x={guide_x} != chevron center x={chevron_center_x}"
            );
        }
    }

    #[test]
    fn chevron_fits_indent_step() {
        const { assert!(EXPLORER_CHEVRON_W < EXPLORER_INDENT_STEP) };
    }

    #[test]
    fn label_avail_px_decreases_with_depth() {
        let d0 = label_avail_px(0, false);
        let d1 = label_avail_px(1, false);
        assert!(d1 < d0, "deeper nesting reduces label width: {d1} < {d0}");
    }

    #[test]
    fn git_badge_reduces_label_width() {
        let without = label_avail_px(2, false);
        let with_badge = label_avail_px(2, true);
        assert!(with_badge < without, "git badge reduces label width");
    }

    #[test]
    fn truncate_uses_typographic_ellipsis() {
        let result = truncate_explorer_label("canvas_cursor_paint.rs", 3, false);
        assert!(
            result.ends_with("…"),
            "should end with typographic ellipsis: {result}"
        );
    }

    #[test]
    fn truncate_keeps_short_names_untouched() {
        let result = truncate_explorer_label("foo.rs", 0, false);
        assert_eq!(result, "foo.rs");
    }
}
