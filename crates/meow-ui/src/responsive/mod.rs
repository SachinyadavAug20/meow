//! Pure responsive layout solver for the Meow workbench.
//!
//! All functions are **pure** (no `gpui`, no window handles, no I/O): they
//! take numeric viewport dimensions and return clamped layout numbers. Call
//! sites read `window.bounds()` on every render and feed it here, so layout
//! never goes stale after a resize or tile event.
//!
//! Invariants (asserted in tests):
//!   `rail + sidebar + editor + luna <= viewport_w`
//!   `chrome + editor + drawer <= viewport_h`

use crate::tokens::{
    BOTTOM_DRAWER_DEFAULT_H, BOTTOM_DRAWER_MIN_H, RAIL_W, SIDEBAR_W, STATUS_BAR_H, TAB_BAR_H,
};

/// Horizontal viewport tier, derived from width only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewportTier {
    /// `< 900px`: narrow Hyprland quarter/half tile or small window.
    #[default]
    Compact,
    /// `900px .. 1360px`: laptop / 720p–1366px class.
    Medium,
    /// `>= 1360px`: 1080p / 1440p / 4K class.
    Wide,
}

impl ViewportTier {
    pub fn from_width(w: f32) -> Self {
        if w < 900.0 {
            ViewportTier::Compact
        } else if w < 1360.0 {
            ViewportTier::Medium
        } else {
            ViewportTier::Wide
        }
    }
}

/// Whether the viewport is "short" (Hyprland quarter tile / vertical split).
pub fn is_short_height(h: f32) -> bool {
    h < 620.0
}

/// User preferences that influence layout (mutable at runtime via settings /
/// drag resizers).
#[derive(Debug, Clone, Copy, Default)]
pub struct LayoutPrefs {
    /// Desired left sidebar width (px). Default `248px`.
    pub desired_sidebar_w: f32,
    /// Desired right Luna dock width (px). Default `360px`.
    pub desired_luna_w: f32,
    /// Desired bottom drawer height (px). Default `220px`.
    pub desired_drawer_h: f32,
}

impl LayoutPrefs {
    pub fn new() -> Self {
        Self {
            desired_sidebar_w: SIDEBAR_W,
            desired_luna_w: 360.0,
            desired_drawer_h: BOTTOM_DRAWER_DEFAULT_H,
        }
    }
}

/// Result of [`solve_workbench_layout`]: the effective (clamped) geometry for
/// each chrome region, all guaranteed to fit within the viewport.
#[derive(Debug, Clone, Copy)]
pub struct WorkbenchLayout {
    pub tier: ViewportTier,
    pub short_height: bool,
    /// Left activity rail width (fixed).
    pub rail_w: f32,
    /// Effective left sidebar width (clamped to `0.35 * viewport_w`).
    pub sidebar_w: f32,
    /// Effective editor canvas width (fills remainder).
    pub editor_w: f32,
    /// Effective editor canvas height (fills remainder below chrome).
    pub editor_h: f32,
    /// Effective right Luna dock width (clamped to `0.40 * viewport_w`).
    pub luna_w: f32,
    /// Effective bottom drawer height (clamped to `0.45 * viewport_h`).
    pub drawer_h: f32,
    /// Sticky Scroll max pinned rows (`1` on short height, else `3`).
    pub sticky_scroll_max_rows: usize,
    /// Whether the minimap should be auto-hidden (Compact + both side panels).
    pub hide_minimap: bool,
}

/// Solve the full workbench geometry from live viewport dimensions.
/// Guarantees the editor canvas stays above a readable floor, clamps each
/// chrome panel to a fraction of the viewport, collapses a side panel on
/// compact widths, and caps Sticky Scroll / drawer on short heights.
pub fn solve_workbench_layout(
    viewport_w: f32,
    viewport_h: f32,
    prefs: LayoutPrefs,
    left_panel_open: bool,
    right_panel_open: bool,
    bottom_drawer_open: bool,
    left_panel_focused: bool,
) -> WorkbenchLayout {
    let tier = ViewportTier::from_width(viewport_w);
    let short_height = is_short_height(viewport_h);

    const MIN_EDITOR_W: f32 = 260.0;
    const MIN_EDITOR_H: f32 = 140.0;
    const CHROME_H: f32 = TAB_BAR_H + STATUS_BAR_H; // tab bar + status bar

    let rail_w = RAIL_W;

    // Left sidebar: clamp desired to 35% of viewport width.
    let max_sidebar_w = (viewport_w * 0.35).max(0.0);
    let mut sidebar_w = if left_panel_open {
        prefs.desired_sidebar_w.clamp(0.0, max_sidebar_w)
    } else {
        0.0
    };

    // Right Luna dock: clamp desired to 40% of viewport width.
    let max_luna_w = (viewport_w * 0.40).max(0.0);
    let mut luna_w = if right_panel_open {
        prefs.desired_luna_w.clamp(0.0, max_luna_w)
    } else {
        0.0
    };

    // Bottom drawer: clamp desired to 45% of viewport height.
    let max_drawer_h = (viewport_h * 0.45).max(0.0);
    let mut drawer_h = if bottom_drawer_open {
        prefs
            .desired_drawer_h
            .clamp(BOTTOM_DRAWER_MIN_H, max_drawer_h.max(BOTTOM_DRAWER_MIN_H))
    } else {
        0.0
    };

    // Compact width protection.
    let mut hide_minimap = false;
    if tier == ViewportTier::Compact && left_panel_open && right_panel_open {
        // Both side panels open on a narrow window: the editor would be
        // crushed. Collapse the non-focused side panel so code stays readable.
        let needed = rail_w + sidebar_w + luna_w + MIN_EDITOR_W;
        if needed > viewport_w {
            if left_panel_focused {
                // Keep the focused left sidebar, collapse the right dock.
                luna_w = 0.0;
            } else {
                // Keep the right dock, collapse the left sidebar.
                sidebar_w = 0.0;
            }
            hide_minimap = true;
        } else {
            hide_minimap = true; // minimap too cramped on compact anyway
        }
    } else if tier == ViewportTier::Compact {
        hide_minimap = true;
    }

    // Editor canvas: fill the remainder, clamped to a readable floor.
    let used_w = rail_w + sidebar_w + luna_w;
    let mut editor_w = (viewport_w - used_w).max(MIN_EDITOR_W);
    // If the viewport itself is narrower than the floor, degrade gracefully:
    // let the editor take whatever remains (may be < MIN_EDITOR_W).
    if used_w + MIN_EDITOR_W > viewport_w {
        editor_w = (viewport_w - used_w).max(0.0);
    }

    // Editor height: fill below chrome, minus drawer.
    let drawer_h_for_height = if bottom_drawer_open { drawer_h } else { 0.0 };
    let mut editor_h = (viewport_h - CHROME_H - drawer_h_for_height).max(MIN_EDITOR_H);
    if CHROME_H + drawer_h_for_height + MIN_EDITOR_H > viewport_h {
        editor_h = (viewport_h - CHROME_H - drawer_h_for_height).max(0.0);
    }

    // Short height: tighten drawer max so the canvas never disappears.
    if short_height && bottom_drawer_open {
        let short_max_drawer = (viewport_h * 0.25).max(0.0);
        drawer_h = drawer_h.min(short_max_drawer).max(BOTTOM_DRAWER_MIN_H);
        editor_h = (viewport_h - CHROME_H - drawer_h).max(MIN_EDITOR_H);
    }

    let sticky_scroll_max_rows = if short_height { 1 } else { 3 };

    WorkbenchLayout {
        tier,
        short_height,
        rail_w,
        sidebar_w,
        editor_w,
        editor_h,
        luna_w,
        drawer_h,
        sticky_scroll_max_rows,
        hide_minimap,
    }
}

/// Clamp a modal's ideal size to the viewport, returning `(w, h)` floored at a
/// readable minimum so it never clips off-screen.
pub fn clamp_modal_size(
    viewport_w: f32,
    viewport_h: f32,
    ideal_w: f32,
    ideal_h: f32,
    margin: f32,
) -> (f32, f32) {
    let min_w = 240.0;
    let min_h = 180.0;
    let max_w = (viewport_w - 2.0 * margin).max(min_w);
    let max_h = (viewport_h - 2.0 * margin).max(min_h);
    (ideal_w.clamp(min_w, max_w), ideal_h.clamp(min_h, max_h))
}

/// Clamp a popup against the viewport; returns the clamped `(w, h)`.
pub fn clamp_popup_size(
    viewport_w: f32,
    viewport_h: f32,
    ideal_w: f32,
    ideal_h: f32,
) -> (f32, f32) {
    clamp_modal_size(viewport_w, viewport_h, ideal_w, ideal_h, 16.0)
}

/// Truncate breadcrumb segments so the active filename stays visible on narrow
/// panes, collapsing leading/middle segments into `…`. `max_chars` is the
/// rough character budget for the visible prefix.
pub fn truncate_breadcrumbs(segments: &[String], max_chars: usize) -> Vec<String> {
    if segments.is_empty() {
        return vec![];
    }
    let total: usize = segments.iter().map(|s| s.len()).sum();
    if total <= max_chars {
        return segments.to_vec();
    }
    // Always keep the last (active) segment fully visible.
    let last = segments.last().cloned().unwrap_or_default();
    if segments.len() == 1 {
        return vec![last];
    }
    let mut out: Vec<String> = Vec::with_capacity(segments.len());
    let mut budget = max_chars.saturating_sub(last.len()).saturating_sub(1); // room for "…"
    // Walk from second-to-last backwards, keeping as many trailing segments
    // as fit.
    let mut kept_tail: Vec<&String> = Vec::new();
    for seg in segments[..segments.len() - 1].iter().rev() {
        if seg.len() < budget {
            budget -= seg.len() + 1; // +1 for the " › " separator
            kept_tail.push(seg);
        } else {
            break;
        }
    }
    if kept_tail.is_empty() {
        out.push("…".to_string());
    } else {
        out.push("…".to_string());
        for seg in kept_tail.into_iter().rev() {
            out.push(seg.clone());
        }
    }
    out.push(last);
    out
}

/// Status bar cell visibility tiers by viewport width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusBarCell {
    Mode,
    GitBranch,
    Diagnostics,
    CursorPos,
    Encoding,
    LineEnding,
    Indentation,
    LspStatus,
    Language,
}

/// Whether a status bar cell should be shown at the given viewport width.
pub fn status_bar_cell_visible(cell: StatusBarCell, viewport_w: f32) -> bool {
    match cell {
        StatusBarCell::Mode
        | StatusBarCell::GitBranch
        | StatusBarCell::Diagnostics
        | StatusBarCell::CursorPos
        | StatusBarCell::Language => true,
        StatusBarCell::Encoding | StatusBarCell::LineEnding => viewport_w >= 900.0,
        StatusBarCell::Indentation | StatusBarCell::LspStatus => viewport_w >= 700.0,
    }
}

#[cfg(test)]
mod tests;
