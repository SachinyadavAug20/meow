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
pub const TEXT_MICRO: f32 = 11.0; // badges, compact keycaps, git status letter
pub const TEXT_CHROME: f32 = 12.0; // status bar, breadcrumb, modal footer, section headers
pub const TEXT_UI: f32 = 13.0; // tabs, explorer rows, home card rows, modal rows, buttons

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

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Bottom Drawer (integrated runner / problems / todos) geometry.       │
/// │ Default height `220px`, resizable `120px..520px`.                    │
/// └──────────────────────────────────────────────────────────────────────┘
pub const BOTTOM_DRAWER_DEFAULT_H: f32 = 220.0;
pub const BOTTOM_DRAWER_MIN_H: f32 = 120.0;
pub const BOTTOM_DRAWER_MAX_H: f32 = 520.0;

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Panel resizer geometry: 1px visual sash with a 4px hit target.       │
/// └──────────────────────────────────────────────────────────────────────┘
pub const RESIZER_VISUAL_W: f32 = 1.0;
pub const RESIZER_HIT_W: f32 = 4.0;
/// Minimap width (mirrors `crate::minimap::MINIMAP_WIDTH`).
pub const MINIMAP_W: f32 = 56.0;
/// Modal search/command header — one fixed height across all four modals.
pub const MODAL_HEADER_H: f32 = 38.0;
/// Modal footer hint bar — one fixed height across all four modals.
pub const MODAL_FOOTER_H: f32 = 28.0;

/// Modal responsive sizing constraints.
pub const MODAL_MAX_W_SINGLE: f32 = 620.0;
pub const MODAL_MAX_W_SPLIT: f32 = 860.0;
pub const MODAL_MAX_H: f32 = 502.0; // 38 header + 28 footer + 16 pad + 14*30 rows = 502

/// Bottom-anchored Command Sheet dimensions.
///
/// The sheet floats above the Status Bar so the editor/Home Screen stays
/// visible and in focus behind a light scrim.
pub const SHEET_W_SINGLE: f32 = 860.0; // Fuzzy Finder, Command Palette, Theme Picker
pub const SHEET_W_SPLIT: f32 = 1180.0; // Live Grep (2-pane)
pub const PICKER_FOOTER_H: f32 = 30.0; // pinned footer height
/// Scrollable middle list height: 12 rows (~360px) so the Command Palette
/// shows ~10–12 commands, the Fuzzy Finder shows 12 files, Live Grep shows
/// 12 matches, and the Theme Picker shows all 11 themes at once.
pub const PICKER_LIST_H: f32 = 12.0 * MODAL_ROW_H; // ~360px for 12 clean rows
/// Total sheet max height: header (38) + list (360) + footer (30) + slack.
pub const SHEET_MAX_H: f32 = 440.0;

/// Helper: wrap a value in `gpui::px` for concise call sites.
pub fn sp(value: f32) -> gpui::Pixels {
    px(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacing_scale_increases() {
        let values = [SPACE_XS, SPACE_SM, SPACE_MD, SPACE_LG, SPACE_XL, SPACE_2XL];
        let mut prev = 0.0;
        for v in values {
            assert!(v > prev, "spacing scale must strictly increase");
            prev = v;
        }
    }

    #[test]
    fn chrome_heights_are_positive() {
        const {
            assert!(RAIL_W > 0.0);
            assert!(SIDEBAR_W > 0.0);
            assert!(HEADER_ROW_H > 0.0);
            assert!(TAB_BAR_H > 0.0);
            assert!(STATUS_BAR_H > 0.0);
            assert!(EXPLORER_ROW_H > 0.0);
            assert!(MODAL_HEADER_H > 0.0);
            assert!(MODAL_FOOTER_H > 0.0);
        };
    }

    #[test]
    fn modal_constraints_sane() {
        const {
            assert!(MODAL_MAX_W_SINGLE < MODAL_MAX_W_SPLIT);
            assert!(MODAL_MAX_H > 0.0);
        };
    }

    #[test]
    fn explorer_row_height() {
        const { assert!(EXPLORER_ROW_H == 26.0) };
    }
}
