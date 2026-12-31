use crate::view::EditorView;
use gpui::{FocusHandle, Focusable, ScrollStrategy};
use meow_core::{Buffer, wrap_words::wrap_line_words};

/// Pure scroll-offset computation using GPUI's negative-y convention.
///
/// `current_y` is `0.0` at the top and `-max_y` at the bottom. `dy_down > 0.0`
/// means "scroll down (reveal lower content)". Result is clamped to
/// `[-max_y.abs(), 0.0]`.
pub(crate) fn compute_scroll_offset(current_y: f32, max_y: f32, dy_down: f32) -> f32 {
    let next_y = current_y - dy_down;
    next_y.clamp(-max_y.abs(), 0.0)
}

/// Scroll the explorer's selected row into the visible viewport using GPUI's
/// native `UniformListScrollHandle::scroll_to_item` with `ScrollStrategy`.
///
/// `strategy = ScrollStrategy::Center` centers the revealed file
/// (Ctrl+F / reveal); `ScrollStrategy::Top` edge-tracks on `j`/`k`/page
/// navigation.
pub(crate) fn scroll_explorer_to(view: &mut EditorView, idx: usize, strategy: ScrollStrategy) {
    let selected = {
        let Some(e) = &view.session.explorer else {
            return;
        };
        idx.min(e.items.len().saturating_sub(1))
    };
    view.explorer_scroll_handle
        .scroll_to_item(selected, strategy);
}

/// Number of rows of lookahead padding when navigating the Explorer with
/// `j`/`k`/arrow keys. The viewport scrolls so the selection never gets
/// closer than 3 rows to the top or bottom edge.
pub(crate) const EXPLORER_SCROLLOFF: usize = 3;

/// Pure helper: compute the scroll target index with lookahead scrolloff.
///
/// When moving down, the target is `selected + scrolloff` (clamped to
/// `total - 1`) so the cursor stays `scrolloff` rows above the bottom edge.
/// When moving up, the target is `selected.saturating_sub(scrolloff)` so
/// the cursor stays `scrolloff` rows below the top edge.
///
/// Returns `0` when `total == 0`.
pub(crate) fn explorer_scroll_target(
    selected: usize,
    delta_down: bool,
    total: usize,
    scrolloff: usize,
) -> usize {
    if total == 0 {
        return 0;
    }
    let last = total.saturating_sub(1);
    if delta_down {
        selected.saturating_add(scrolloff).min(last)
    } else {
        selected.saturating_sub(scrolloff)
    }
}

/// Compute the number of screen rows that fill the viewport with zero gap,
/// using strict `.floor()` so the bottom row is never half-clipped behind the
/// status bar. We subtract `TOP_PAD` plus a small 6px buffer so the last
/// painted row always has full cell height clearance above the status bar.
///
/// `chrome_h` is the total height of fixed chrome (tab bar + breadcrumb when
/// shown + status bar). `canvas_h = win_h - chrome_h`.
pub(crate) fn compute_screen_rows(canvas_h: f32, cell_h: f32) -> usize {
    let viewport_h = (canvas_h - crate::canvas::canvas_painting::TOP_PAD - 6.0).max(cell_h);
    ((viewport_h / cell_h).floor() as usize).max(1)
}

impl EditorView {
    /// Sync vertical scroll to the active buffer's cursor position, applying
    /// scrolloff and wrap-aware bottom-edge guard.
    ///
    /// Uses `screen_rows` (computed with strict `.floor()`) so the bottom row
    /// is never half-clipped behind the status bar. Respects `scrolloff` on
    /// every cursor movement, and when soft wrap is on, counts actual visual
    /// wrapped rows to guarantee the cursor line is never pushed off the
    /// bottom of the screen.
    pub(crate) fn sync_scroll(&mut self, cursor_line: usize) {
        let line_count = self.get_buffer().map(|buf| buf.line_count()).unwrap_or(0);
        let screen_rows = self.screen_rows;
        let scrolloff = self.session.workspace.scrolloff;
        let buf = self.get_buffer();
        if line_count == 0 {
            self.session.workspace.scroll_top = 0;
            return;
        }
        let eff_so = scrolloff.min(screen_rows.saturating_sub(1) / 2);
        let max_top = line_count.saturating_sub(screen_rows);
        let mut new_top = self.session.workspace.scroll_top;
        // If cursor is above the top scrolloff margin, scroll up.
        if cursor_line < new_top.saturating_add(eff_so) {
            new_top = cursor_line.saturating_sub(eff_so);
        }
        // If cursor is below the bottom scrolloff margin, scroll down.
        let bottom_limit =
            new_top.saturating_add(screen_rows.saturating_sub(1).saturating_sub(eff_so));
        if cursor_line > bottom_limit {
            new_top =
                cursor_line.saturating_sub(screen_rows.saturating_sub(1).saturating_sub(eff_so));
        }
        // Wrap-aware bottom-edge guard: when soft wrap is on, count visual
        // wrapped rows from new_top to cursor_line; if the cursor's visual row
        // exceeds screen_rows (minus scrolloff unless at EOF), scroll down one
        // line at a time until the cursor is fully visible.
        if self.session.workspace.wrap {
            let canvas_w = self.canvas_width.max(1.0);
            let max_cols = (canvas_w / self.cell_w).max(1.0) as usize;
            let limit = if cursor_line == line_count.saturating_sub(1) {
                screen_rows
            } else {
                screen_rows.saturating_sub(eff_so)
            };
            let mut visual_rows_to_cursor = 0usize;
            for line_idx in new_top..=cursor_line {
                if let Some(b) = buf
                    && let Some(line_text) = b.line_str(line_idx)
                {
                    visual_rows_to_cursor += wrap_line_words(&line_text, max_cols).len();
                }
            }
            while visual_rows_to_cursor > limit && new_top < max_top {
                new_top += 1;
                visual_rows_to_cursor = 0;
                for line_idx in new_top..=cursor_line {
                    if let Some(b) = buf
                        && let Some(line_text) = b.line_str(line_idx)
                    {
                        visual_rows_to_cursor += wrap_line_words(&line_text, max_cols).len();
                    }
                }
            }
        }
        new_top = new_top.min(max_top);
        self.session.workspace.scroll_top = new_top;
    }

    /// Auto-pan horizontally so the cursor stays visible with a 4-col margin.
    /// Called after every cursor move.
    pub(crate) fn sync_horizontal_scroll(
        &mut self,
        cursor_line: usize,
        cursor_col: usize,
        canvas_width: f32,
    ) {
        // Soft wrapping is on: lines wrap instead of scrolling horizontally, so
        // keep `scroll_left` at 0 and leave horizontal panning disabled.
        if self.session.workspace.wrap {
            return;
        }
        let line_len = self
            .get_buffer()
            .map(|buf| buf.line_len(cursor_line).unwrap_or(0))
            .unwrap_or(0);
        let visible_cols = (canvas_width / self.cell_w).max(1.0) as usize;
        let margin = 4usize;
        let scroll_left = &mut self.session.workspace.scroll_left;
        // If cursor is past the right edge, scroll right.
        if cursor_col
            >= scroll_left
                .saturating_add(visible_cols)
                .saturating_sub(margin)
        {
            *scroll_left = cursor_col
                .saturating_sub(visible_cols)
                .saturating_add(margin);
        }
        // If cursor is left of the visible area, scroll left.
        else if cursor_col < *scroll_left {
            *scroll_left = cursor_col;
        }
        // Don't scroll past the end of the line.
        *scroll_left = (*scroll_left).min(line_len);
    }

    /// Get the active buffer.
    pub(crate) fn get_buffer(&self) -> Option<&Buffer> {
        self.session.workspace.active_buffer()
    }
}

impl Focusable for EditorView {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

#[cfg(test)]
mod scroll_tests {
    use super::*;
    #[test]
    fn explorer_scroll_target_down_middle() {
        // Moving down from the middle: target = selected + scrolloff.
        assert_eq!(explorer_scroll_target(10, true, 100, 3), 13);
    }

    #[test]
    fn explorer_scroll_target_up_middle() {
        // Moving up from the middle: target = selected - scrolloff.
        assert_eq!(explorer_scroll_target(10, false, 100, 3), 7);
    }

    #[test]
    fn explorer_scroll_target_down_at_top() {
        // Near top edge: scrolloff clamps so selection stays visible.
        assert_eq!(explorer_scroll_target(2, true, 100, 3), 5);
    }

    #[test]
    fn explorer_scroll_target_up_at_bottom() {
        // Near bottom edge: scrolloff clamps so selection stays visible.
        assert_eq!(explorer_scroll_target(97, false, 100, 3), 94);
    }

    #[test]
    fn explorer_scroll_target_clamped() {
        // Target cannot exceed last index.
        assert_eq!(explorer_scroll_target(98, true, 100, 3), 99);
        assert_eq!(explorer_scroll_target(2, false, 100, 3), 0);
    }

    #[test]
    fn explorer_scroll_target_small_total() {
        // total < scrolloff: clamps correctly.
        assert_eq!(explorer_scroll_target(0, true, 2, 3), 1);
        assert_eq!(explorer_scroll_target(1, true, 2, 3), 1);
        assert_eq!(explorer_scroll_target(1, false, 2, 3), 0);
    }
}
