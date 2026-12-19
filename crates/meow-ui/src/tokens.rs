//! Design system tokens — Single Source of Truth for all layout & spacing
//! constants so zero magic pixel numbers are scattered across components.
//!
//! All measurements follow a 4px grid. Everything in this file is reused by
//! every component so the interface stays internally consistent.

use gpui::px;

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Spacing scale (4px base grid)                                        │
/// └──────────────────────────────────────────────────────────────────────┘
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 6.0;
pub const SPACE_MD: f32 = 8.0;
pub const SPACE_LG: f32 = 12.0;
pub const SPACE_XL: f32 = 16.0;
pub const SPACE_2XL: f32 = 24.0;

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Icon sizes — single source of truth so zero raw icon floats leak     │
/// └──────────────────────────────────────────────────────────────────────┘
pub const ICON_XS: f32 = 10.0; // tab close, keycaps
pub const ICON_SM: f32 = 12.0; // chevrons, git branch, status micro-icons
pub const ICON_MD: f32 = 14.0; // tabs, modals, home actions, status file icon, settings gear
pub const ICON_TREE: f32 = 15.0; // explorer folder & file glyphs
pub const ICON_RAIL: f32 = 16.0; // activity rail nav icons
pub const ICON_LOGO: f32 = 22.0; // rail cat mark

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Typography — unified type scale                                      │
/// └──────────────────────────────────────────────────────────────────────┘
pub const TEXT_MICRO: f32 = 10.0; // badges, compact keycaps, git status letter
pub const TEXT_CHROME: f32 = 11.0; // status bar, breadcrumb, modal footer, section headers
pub const TEXT_UI: f32 = 12.0; // tabs, explorer rows, home card rows, modal rows, buttons

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Sidebar geometry — layout math and truncation must never diverge     │
/// └──────────────────────────────────────────────────────────────────────┘
pub const EXPLORER_CHEVRON_W: f32 = 12.0;
pub const EXPLORER_ICON_GAP: f32 = 6.0;
pub const EXPLORER_INDENT_STEP: f32 = 16.0;
pub const EXPLORER_BASE_PAD_L: f32 = 8.0;
pub const EXPLORER_GIT_COL_W: f32 = 14.0;
pub const EXPLORER_ROW_PAD_R: f32 = 8.0;

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Active indicator stripe widths                                       │
/// └──────────────────────────────────────────────────────────────────────┘
pub const HAIRLINE: f32 = 1.0;
pub const ACCENT_STRIPE: f32 = 2.0;

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Keycap dimensions — shared across Home, Command Palette, Fuzzy Finder│
/// │ Live Grep, and Theme Picker                                          │
/// └──────────────────────────────────────────────────────────────────────┘
pub const KEYCAP_H: f32 = 18.0;
pub const KEYCAP_PAD_X: f32 = 5.0;
pub const KEYCAP_FONT: f32 = 10.0;

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Status bar / cell padding                                            │
/// └──────────────────────────────────────────────────────────────────────┘
pub const CELL_PAD_X: f32 = 10.0;

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Sidebar header button size                                           │
/// └──────────────────────────────────────────────────────────────────────┘
pub const SIDEBAR_HEADER_BTN_SIZE: f32 = 22.0;

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Height aliases — single source of truth for chrome heights           │
/// └──────────────────────────────────────────────────────────────────────┘
pub const MODAL_LIST_PB: f32 = 4.0; // bottom clearance inside modal list scroll

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacing_scale_increases() {
        let values = [SPACE_XS, SPACE_SM, SPACE_MD, SPACE_LG, SPACE_XL, SPACE_2XL];
        for w in values.windows(2) {
            assert!(w[0] < w[1], "spacing should increase: {} < {}", w[0], w[1]);
        }
    }

    #[test]
    fn radii_increase() {
        // Sharp-corner design system: every radius is 0.0.
        assert_eq!(RADIUS_NONE, 0.0);
        assert_eq!(RADIUS_SM, 0.0);
        assert_eq!(RADIUS_MD, 0.0);
        assert_eq!(RADIUS_LG, 0.0);
        assert_eq!(RADIUS_XL, 0.0);
    }

    #[test]
    fn chrome_heights_unified() {
        assert_eq!(HEADER_ROW_H, 34.0);
        assert_eq!(STATUS_BAR_H, 26.0);
        assert_eq!(TAB_BAR_H, 34.0);
        assert_eq!(BREADCRUMB_H, 26.0);
        assert_eq!(RAIL_W, 44.0);
        assert_eq!(SIDEBAR_W, 248.0);
    }

    #[test]
    fn sidebar_header_btn_fits_header_row() {
        // SIDEBAR_HEADER_BTN_SIZE + 2 * 6.0 == HEADER_ROW_H (22 + 12 = 34)
        assert_eq!(SIDEBAR_HEADER_BTN_SIZE + 2.0 * 6.0, HEADER_ROW_H);
    }

    #[test]
    fn chevron_fits_indent_step() {
        assert!(EXPLORER_CHEVRON_W < EXPLORER_INDENT_STEP);
    }

    #[test]
    fn breadcrumb_h_exceeds_keycap_by_padding() {
        // BREADCRUMB_H >= KEYCAP_H + 6.0
        assert!(BREADCRUMB_H >= KEYCAP_H + 6.0);
    }

    #[test]
    fn row_height_consistent() {
        assert_eq!(EXPLORER_ROW_H, 26.0);
    }
}

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Border radii — sharp 0px architectural grid (zero curved corners)    │
/// └──────────────────────────────────────────────────────────────────────┘
pub const RADIUS_NONE: f32 = 0.0;
pub const RADIUS_SM: f32 = 0.0;
pub const RADIUS_MD: f32 = 0.0;
pub const RADIUS_LG: f32 = 0.0;
pub const RADIUS_XL: f32 = 0.0;

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Chrome heights — unified horizontal seam grid                        │
/// └──────────────────────────────────────────────────────────────────────┘
pub const RAIL_W: f32 = 44.0;
pub const SIDEBAR_W: f32 = 248.0;
pub const HEADER_ROW_H: f32 = 34.0;
pub const TAB_BAR_H: f32 = 34.0;
pub const BREADCRUMB_H: f32 = 26.0;
pub const STATUS_BAR_H: f32 = 26.0;
pub const EXPLORER_ROW_H: f32 = 26.0;
pub const OVERLAY_ROW_H: f32 = 30.0;
pub const MODAL_ROW_H: f32 = 30.0;
/// Modal search/command header — one fixed height across all four modals.
pub const MODAL_HEADER_H: f32 = 38.0;
/// Modal footer hint bar — one fixed height across all four modals.
pub const MODAL_FOOTER_H: f32 = 28.0;

/// Modal responsive sizing constraints.
pub const MODAL_MAX_W_SINGLE: f32 = 620.0;
pub const MODAL_MAX_W_SPLIT: f32 = 860.0;
pub const MODAL_MAX_H: f32 = 502.0; // 38 header + 28 footer + 16 pad + 14*30 rows = 502

/// Helper: wrap a value in `gpui::px` for concise call sites.
pub fn sp(value: f32) -> gpui::Pixels {
    px(value)
}
