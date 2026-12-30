//! Pure hit-test math for the editor canvas.
//!
//! Converts screen pixels to buffer `(line, col)` using the canvas's own
//! painted hit box, independent of the activity rail, sidebar, tab bar, and
//! breadcrumbs. Zero `gpui` — fully unit-testable.

/// Exact painted canvas bounds for hit-testing mouse clicks/drags. Written by
/// the canvas paint pass every frame so mouse coordinates map to buffer
/// coordinates regardless of rail/sidebar/tab-bar/breadcrumbs offset.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CanvasHitBox {
    /// Actual canvas left X (after rail + sidebar).
    pub origin_x: f32,
    /// Actual canvas top Y (after tab bar + breadcrumbs).
    pub origin_y: f32,
    pub width: f32,
    pub height: f32,
    /// Actual painted gutter/line-number width before text column 0.
    pub gutter_w: f32,
    /// Height of the sticky-scroll header strip pinned at the canvas top
    /// (`pinned_rows * line_height`). Subtracted from the click Y before
    /// mapping to a buffer line so clicks land on the correct line.
    pub sticky_header_h: f32,
}

/// Pure bounds check: is `(px, py)` inside the canvas hit box `hb`?
pub(crate) fn canvas_contains_pure(hb: CanvasHitBox, px: f32, py: f32) -> bool {
    px >= hb.origin_x
        && py >= hb.origin_y
        && px <= hb.origin_x + hb.width
        && py <= hb.origin_y + hb.height
}

/// Pure hit-test math: `(line, col)` for a point inside the canvas.
///
/// * Clicks in the gutter (`canvas_x <= gutter_w`) map to column 0.
/// * Character columns use `.round()` so clicking the left half of a character
///   places the cursor before it and the right half after it.
pub(crate) fn hit_test_coords_pure(
    hb: CanvasHitBox,
    px: f32,
    py: f32,
    scroll_top: usize,
    scroll_left: usize,
    cell_w: f32,
    cell_h: f32,
) -> (usize, usize) {
    let safe_w = cell_w.max(1.0);
    let safe_h = cell_h.max(1.0);
    let canvas_x = px - hb.origin_x;
    // Subtract the sticky-scroll header strip so clicks land on the correct
    // buffer line instead of drifting by `pinned_rows` lines.
    let canvas_y = (py - hb.origin_y - hb.sticky_header_h).max(0.0);
    let line = (scroll_top as f32 + (canvas_y / safe_h).floor()).max(0.0) as usize;
    let col = if canvas_x <= hb.gutter_w {
        0
    } else {
        (((canvas_x - hb.gutter_w) / safe_w) + scroll_left as f32)
            .round()
            .max(0.0) as usize
    };
    (line, col)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hitbox(origin_x: f32, origin_y: f32, w: f32, h: f32, gutter_w: f32) -> CanvasHitBox {
        CanvasHitBox {
            origin_x,
            origin_y,
            width: w,
            height: h,
            gutter_w,
            sticky_header_h: 0.0,
        }
    }

    #[test]
    fn hit_test_coords_maps_inside_canvas() {
        let hb = hitbox(44.0, 42.0, 800.0, 600.0, 32.0);
        // Click at text origin (right after gutter), first visible line (1px
        // into the cell, clearly left half -> col 0).
        let (line, col) = hit_test_coords_pure(hb, 44.0 + 32.0 + 1.0, 42.0 + 8.0, 0, 0, 8.0, 16.0);
        assert_eq!(line, 0);
        assert_eq!(col, 0);
    }

    #[test]
    fn hit_test_coords_rounds_character_snapping() {
        let hb = hitbox(44.0, 42.0, 800.0, 600.0, 32.0);
        // cell_w = 8.0; clicking 3px into a cell (left half) -> before, 6px -> after.
        let (_, left) = hit_test_coords_pure(hb, 44.0 + 32.0 + 3.0, 42.0, 0, 0, 8.0, 16.0);
        let (_, right) = hit_test_coords_pure(hb, 44.0 + 32.0 + 6.0, 42.0, 0, 0, 8.0, 16.0);
        assert_eq!(left, 0, "left half of char 0 snaps to col 0");
        assert_eq!(right, 1, "right half of char 0 snaps to col 1");
    }

    #[test]
    fn hit_test_coords_applies_scroll_top() {
        let hb = hitbox(44.0, 42.0, 800.0, 600.0, 32.0);
        // canvas_y 100px with cell_h 16 and scroll_top 5 -> line 5 + 6 = 11.
        let (line, _) = hit_test_coords_pure(hb, 44.0 + 40.0, 42.0 + 100.0, 5, 0, 8.0, 16.0);
        assert_eq!(line, 11);
    }

    #[test]
    fn hit_test_coords_applies_scroll_left() {
        let hb = hitbox(44.0, 42.0, 800.0, 600.0, 32.0);
        let (_, col) = hit_test_coords_pure(hb, 44.0 + 32.0 + 80.0, 42.0, 0, 5, 8.0, 16.0);
        assert_eq!(col, 15, "scroll_left 5 plus 10 cells = col 15");
    }

    #[test]
    fn hit_test_coords_gutter_click_is_col_zero() {
        let hb = hitbox(44.0, 42.0, 800.0, 600.0, 32.0);
        // Click inside the gutter (left of gutter_w).
        let (line, col) = hit_test_coords_pure(hb, 44.0 + 10.0, 42.0 + 16.0, 0, 0, 8.0, 16.0);
        assert_eq!(line, 1);
        assert_eq!(col, 0);
    }

    #[test]
    fn canvas_contains_pure_accepts_inside_rejects_outside() {
        let hb = hitbox(44.0, 42.0, 800.0, 600.0, 32.0);
        assert!(canvas_contains_pure(hb, 100.0, 100.0));
        assert!(!canvas_contains_pure(hb, 0.0, 100.0)); // left of canvas (sidebar)
        assert!(!canvas_contains_pure(hb, 100.0, 0.0)); // above canvas (tab bar)
        assert!(!canvas_contains_pure(hb, 900.0, 100.0)); // right of canvas
        assert!(!canvas_contains_pure(hb, 100.0, 700.0)); // below canvas
    }

    #[test]
    fn zen_mode_origin_y_zero() {
        // In Zen Mode the canvas starts at the window top (origin_y == 0),
        // since the tab bar and breadcrumbs are hidden.
        let hb = hitbox(0.0, 0.0, 800.0, 600.0, 32.0);
        assert!(canvas_contains_pure(hb, 10.0, 10.0));
        let (line, _) = hit_test_coords_pure(hb, 40.0, 8.0, 0, 0, 8.0, 16.0);
        assert_eq!(line, 0);
    }

    #[test]
    fn hit_test_clamps_negative_and_zero_cell_metrics() {
        let hb = hitbox(44.0, 42.0, 800.0, 600.0, 32.0);
        // Negative coordinates clamp cleanly to (0, 0).
        assert_eq!(
            hit_test_coords_pure(hb, -100.0, -50.0, 0, 0, 8.0, 16.0),
            (0, 0)
        );
        // Zero cell metrics never divide by zero or yield NaN.
        let (line, col) = hit_test_coords_pure(hb, 200.0, 200.0, 0, 0, 0.0, 0.0);
        assert!(line < usize::MAX && col < usize::MAX);
        // Past-EOF / past-EOL clicks return bounded positive values.
        let (eof_line, eol_col) = hit_test_coords_pure(hb, 4000.0, 4000.0, 0, 0, 8.0, 16.0);
        assert!(eof_line > 0 && eol_col > 0);
    }

    /// Sticky Scroll: with `n` pinned header rows (each `line_height` tall),
    /// clicking `n` body lines below the canvas top must map to
    /// `scroll_top + n` — zero off-by-N drift.
    #[test]
    fn hit_test_subtracts_sticky_header_height_zero_drift() {
        let cell_w = 8.0;
        let cell_h = 16.0;
        let origin_x = 44.0;
        let origin_y = 42.0;
        let scroll_top = 10; // body starts at buffer line 10
        let gutter_w = 32.0;

        for pinned in 0usize..=3 {
            let sticky_h = pinned as f32 * cell_h;
            let hb = CanvasHitBox {
                origin_x,
                origin_y,
                width: 800.0,
                height: 600.0,
                gutter_w,
                sticky_header_h: sticky_h,
            };
            // Click one body line below the sticky strip: canvas_y should be
            // cell_h (one line into the body), so line == scroll_top + 1.
            let py = origin_y + sticky_h + cell_h + 2.0;
            let (line, _) = hit_test_coords_pure(
                hb,
                origin_x + gutter_w + 2.0,
                py,
                scroll_top,
                0,
                cell_w,
                cell_h,
            );
            assert_eq!(
                line,
                scroll_top + 1,
                "with {pinned} pinned rows, clicking one body line below the strip must hit line {}",
                scroll_top + 1
            );
        }
    }
}
