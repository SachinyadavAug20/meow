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
/// │ Border radii                                                         │
/// └──────────────────────────────────────────────────────────────────────┘
pub const RADIUS_SM: f32 = 6.0; // keycaps / pills
pub const RADIUS_MD: f32 = 8.0; // rows / buttons
pub const RADIUS_LG: f32 = 12.0; // panels
pub const RADIUS_XL: f32 = 16.0; // modals

/// ┌──────────────────────────────────────────────────────────────────────┐
/// │ Chrome heights                                                       │
/// └──────────────────────────────────────────────────────────────────────┘
pub const RAIL_W: f32 = 48.0;
pub const SIDEBAR_W: f32 = 248.0;
pub const TAB_BAR_H: f32 = 38.0;
pub const BREADCRUMB_H: f32 = 28.0;
pub const STATUS_BAR_H: f32 = 28.0;
pub const EXPLORER_ROW_H: f32 = 28.0;
pub const OVERLAY_ROW_H: f32 = 36.0;
pub const MODAL_ROW_H: f32 = 34.0;
/// Modal search/command header — one fixed height across all four modals.
pub const MODAL_HEADER_H: f32 = 42.0;
/// Modal footer hint bar — one fixed height across all four modals.
pub const MODAL_FOOTER_H: f32 = 32.0;

/// Modal responsive sizing constraints.
pub const MODAL_MAX_W_SINGLE: f32 = 620.0;
pub const MODAL_MAX_W_SPLIT: f32 = 860.0;
pub const MODAL_MAX_H: f32 = 504.0; // 72vh approx at 700px tall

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
        for w in values.windows(2) {
            assert!(w[0] < w[1], "spacing should increase: {} < {}", w[0], w[1]);
        }
    }

    #[test]
    fn radii_increase() {
        assert!(RADIUS_SM < RADIUS_MD);
        assert!(RADIUS_MD < RADIUS_LG);
        assert!(RADIUS_LG < RADIUS_XL);
    }
}
