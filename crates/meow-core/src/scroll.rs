/// Compute the clamped scroll-top for a viewport.
///
/// Pure viewport math with no `usize` underflow risk: every subtraction uses
/// saturating arithmetic, so shrinking a buffer (via `dd`, `dj`, `dG`, `x`,
/// `<BS>`) on a 0-, 1-, or short-line buffer can never panic.
pub fn compute_scroll_top(
    cursor_line: usize,
    scroll_top: usize,
    visible_rows: usize,
    line_count: usize,
) -> usize {
    if line_count == 0 {
        return 0;
    }
    let max_top = line_count.saturating_sub(visible_rows);
    let top = if cursor_line < scroll_top.saturating_add(4) {
        cursor_line.saturating_sub(4)
    } else if cursor_line >= scroll_top.saturating_add(visible_rows.saturating_sub(4)) {
        cursor_line.saturating_sub(visible_rows).saturating_add(5)
    } else {
        scroll_top
    };
    top.min(max_top)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_scroll_top_empty_buffer_always_zero() {
        assert_eq!(compute_scroll_top(0, 0, 5, 0), 0);
        assert_eq!(compute_scroll_top(0, 100, 5, 0), 0);
        assert_eq!(compute_scroll_top(0, 0, 0, 0), 0);
        assert_eq!(compute_scroll_top(0, 0, 40, 0), 0);
    }

    #[test]
    fn compute_scroll_top_single_line_never_scrolls() {
        assert_eq!(compute_scroll_top(0, 0, 5, 1), 0);
        assert_eq!(compute_scroll_top(0, 100, 5, 1), 0);
        assert_eq!(compute_scroll_top(0, 0, 1, 1), 0);
    }

    #[test]
    fn compute_scroll_top_top_region_stays_at_zero() {
        assert_eq!(compute_scroll_top(0, 0, 5, 10), 0);
        assert_eq!(compute_scroll_top(1, 0, 5, 10), 0);
        assert_eq!(compute_scroll_top(2, 0, 5, 10), 0);
        assert_eq!(compute_scroll_top(3, 0, 5, 10), 0);
        assert_eq!(compute_scroll_top(0, 10, 5, 10), 0);
        assert_eq!(compute_scroll_top(3, 10, 5, 10), 0);
    }

    #[test]
    fn compute_scroll_top_follows_cursor_down() {
        // line_count large enough that max_top does not clamp.
        let visible = 5;
        assert_eq!(compute_scroll_top(0, 0, visible, 100), 0);
        assert_eq!(compute_scroll_top(3, 0, visible, 100), 0);
        assert_eq!(compute_scroll_top(4, 0, visible, 100), 5);
        assert_eq!(compute_scroll_top(5, 0, visible, 100), 5);
        assert_eq!(compute_scroll_top(6, 0, visible, 100), 6);
        assert_eq!(compute_scroll_top(7, 0, visible, 100), 7);
        assert_eq!(compute_scroll_top(9, 0, visible, 100), 9);
    }

    #[test]
    fn compute_scroll_top_clamped_to_max_top() {
        assert_eq!(compute_scroll_top(9, 100, 5, 10), 5);
        assert_eq!(compute_scroll_top(9, 0, 5, 10), 5);
        assert_eq!(compute_scroll_top(9, 0, 40, 10), 0); // viewport bigger than buffer
        assert_eq!(compute_scroll_top(0, 0, 40, 10), 0);
    }

    #[test]
    fn compute_scroll_top_viewport_larger_than_buffer() {
        assert_eq!(compute_scroll_top(0, 0, 40, 10), 0);
        assert_eq!(compute_scroll_top(9, 0, 40, 10), 0);
        assert_eq!(compute_scroll_top(9, 50, 40, 10), 0);
    }

    #[test]
    fn compute_scroll_top_visible_rows_zero() {
        // visible_rows == 0 => max_top == line_count.
        // cursor_line=0 hits the top branch (< 4) -> 0; larger cursors scroll +5.
        assert_eq!(compute_scroll_top(0, 0, 0, 10), 0);
        assert_eq!(compute_scroll_top(5, 0, 0, 10), 10);
        assert_eq!(compute_scroll_top(9, 0, 0, 10), 10);
    }

    #[test]
    fn compute_scroll_top_no_underflow_on_shrink() {
        // Simulate rapid `dd`: line_count drops below scroll_top / cursor.
        let mut top = 50;
        for &cursor in &[0, 1, 2, 3, 4, 5] {
            top = compute_scroll_top(cursor, top, 5, 2);
            assert_eq!(top, 0, "scroll_top must clamp to 0 for a 2-line buffer");
        }
    }
}
