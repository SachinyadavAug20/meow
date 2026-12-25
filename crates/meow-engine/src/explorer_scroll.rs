//! Viewport scroll math for the explorer file tree.
//!
//! Pure `std`: zero `gpui`. Computes the new `scroll_top` needed to keep the
//! selected item inside the visible window.

/// Compute the viewport scroll offset needed to keep `selected` inside the
/// visible window `[scroll_top, scroll_top + visible_count)`.
///
/// Returns the new `scroll_top`. When `selected` is already visible, the
/// offset is unchanged. `selected` is clamped to `[0, total)`.
///
/// This is pure (no GPUI, no window) so it can be unit-tested deterministically.
pub fn scroll_into_view(
    selected: usize,
    scroll_top: usize,
    visible_count: usize,
    total: usize,
) -> usize {
    if total == 0 || visible_count == 0 {
        return 0;
    }
    let last = total.saturating_sub(1);
    let selected = selected.min(last);
    if selected < scroll_top {
        return selected;
    }
    let bottom = scroll_top.saturating_add(visible_count);
    if selected >= bottom {
        return selected.saturating_sub(visible_count).saturating_add(1);
    }
    scroll_top
}
