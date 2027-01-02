//! Pure list-selection navigation helpers.
//!
//! Used by overlay pickers (command palette, quick open, symbols, recent
//! projects, recent workspaces, branch switcher, snippets, go-to-symbol,
//! keybindings, ex suggest, @file mention picker, slash prompts) so every
//! picker shares one correct wrap-around selection implementation instead of
//! hand-rolled modulo / if-else blocks.

/// Move the selection by `delta` items, wrapping around both ends of a list
/// of `len` items. Returns the new selected index.
///
/// - An empty list (`len == 0`) returns `0`.
/// - A single-item list always returns `0`.
/// - Positive `delta` moves forward (down); negative moves backward (up).
/// - Wrapping: moving past the last item lands on the first, and vice versa.
/// - `current` is clamped to the valid range, so a stale index never panics.
pub fn move_selection_wrap(current: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    let last = (len - 1) as isize;
    let mut idx = current.min(len - 1) as isize + delta;
    while idx < 0 {
        idx += len as isize;
    }
    while idx > last {
        idx -= len as isize;
    }
    idx as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_list_returns_zero() {
        assert_eq!(move_selection_wrap(0, 0, 1), 0);
        assert_eq!(move_selection_wrap(5, 0, -3), 0);
    }

    #[test]
    fn single_item_always_zero() {
        assert_eq!(move_selection_wrap(0, 1, 100), 0);
        assert_eq!(move_selection_wrap(0, 1, -100), 0);
        assert_eq!(move_selection_wrap(0, 1, 0), 0);
    }

    #[test]
    fn forward_within_bounds() {
        assert_eq!(move_selection_wrap(0, 5, 1), 1);
        assert_eq!(move_selection_wrap(2, 5, 2), 4);
    }

    #[test]
    fn backward_within_bounds() {
        assert_eq!(move_selection_wrap(4, 5, -1), 3);
        assert_eq!(move_selection_wrap(2, 5, -1), 1);
    }

    #[test]
    fn forward_wrap_lands_on_first() {
        assert_eq!(move_selection_wrap(4, 5, 1), 0);
        assert_eq!(move_selection_wrap(3, 5, 3), 1);
    }

    #[test]
    fn backward_wrap_lands_on_last() {
        assert_eq!(move_selection_wrap(0, 5, -1), 4);
        assert_eq!(move_selection_wrap(1, 5, -2), 4);
    }

    #[test]
    fn stale_index_is_clamped() {
        assert_eq!(move_selection_wrap(100, 5, 0), 4);
        assert_eq!(move_selection_wrap(100, 5, 1), 0);
    }

    #[test]
    fn delta_zero_keeps_clamped_index() {
        assert_eq!(move_selection_wrap(2, 5, 0), 2);
    }
}
