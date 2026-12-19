use crate::view::EditorView;
use gpui::{Context, ScrollStrategy, Window};
use meow_core::buffer_kind::{BufferKind, PreviewMode};
use meow_core::wrap_words::wrap_line_words;
impl EditorView {
    /// Returns `true` when the active buffer is currently showing a non-text
    /// preview (Image / PDF / Binary) or a text preview (Markdown / Mermaid /
    /// SVG in `PreviewMode::Preview`). In these states the wheel should drive
    /// the preview viewport scroll handle instead of the code canvas.
    pub(crate) fn is_preview_active(&self) -> bool {
        let buf = match self.session.workspace.active_buffer() {
            Some(b) => b,
            None => return false,
        };
        match buf.kind {
            BufferKind::Image | BufferKind::Pdf | BufferKind::Binary => true,
            BufferKind::Markdown | BufferKind::Mermaid | BufferKind::Svg => {
                buf.preview_mode == PreviewMode::Preview
            }
            _ => false,
        }
    }
    /// Handle a scroll wheel event on the editor canvas.
    ///
    /// Shift + wheel (or x delta) scrolls horizontally; plain wheel scrolls
    /// vertically. When a preview is active, the wheel drives the preview
    /// scroll handle (and Ctrl+wheel zooms image/SVG previews) instead of
    /// hijacking the code canvas line offset.
    pub(crate) fn handle_scroll_wheel(
        &mut self,
        event: &gpui::ScrollWheelEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let delta = event.delta.pixel_delta(gpui::px(14.0));
        let ctrl = event.modifiers.control;
        let shift = event.modifiers.shift;
        // Ctrl + wheel on an image/SVG preview zooms instead of scrolling.
        if ctrl && self.is_image_or_svg_preview() {
            let zoom_in = delta.y.to_f64() < 0.0; // wheel down = negative delta in GPUI
            if zoom_in {
                self.zoom_preview_in(cx);
            } else {
                self.zoom_preview_out(cx);
            }
            cx.notify();
            return;
        }
        // When a preview is active, route the wheel to the preview scroll
        // handle using GPUI's negative-y offset convention.
        if self.is_preview_active() {
            let current = self.preview_scroll_handle.offset();
            let max = self.preview_scroll_handle.max_offset();
            let next_y = (current.y + delta.y).clamp(-max.height, gpui::px(0.0));
            let next_x = (current.x + delta.x).clamp(-max.width, gpui::px(0.0));
            self.preview_scroll_handle
                .set_offset(gpui::point(next_x, next_y));
            cx.notify();
            return;
        }
        // Horizontal scroll (Shift + wheel, or x delta).
        let dx = delta.x.to_f64();
        if dx.abs() >= 1.0 || shift {
            let cols = if dx.abs() >= 1.0 {
                if dx > 0.0 { 3 } else { -3 }
            } else if shift && delta.y.to_f64().abs() >= 1.0 {
                if delta.y.to_f64() > 0.0 { 3 } else { -3 }
            } else {
                0
            };
            self.session.workspace.scroll_left = self
                .session
                .workspace
                .scroll_left
                .saturating_add_signed(cols);
            cx.notify();
            return;
        }
        // Vertical scroll.
        if delta.y.to_f64().abs() < 1.0 {
            return;
        }
        self.session.workspace.scroll_top = self
            .session
            .workspace
            .scroll_top
            .saturating_add_signed(if delta.y.to_f64() > 0.0 { 3 } else { -3 });
        cx.notify();
    }
    /// `true` when the active buffer is an Image or SVG preview (which support
    /// Ctrl+wheel zoom).
    pub(crate) fn is_image_or_svg_preview(&self) -> bool {
        matches!(
            self.session.workspace.active_buffer().map(|b| b.kind),
            Some(BufferKind::Image) | Some(BufferKind::Svg)
        )
    }
    /// Set the editor font size, clamped to [10.0, 26.0], re-deriving
    /// `cell_h` and invalidating the shaped-line cache so zoom is crisp.
    pub(crate) fn set_font_size(&mut self, new_size: f32, cx: &mut Context<Self>) {
        let clamped = new_size.clamp(10.0, 26.0);
        if (clamped - self.font_size).abs() < f32::EPSILON {
            return;
        }
        self.font_size = clamped;
        // Invalidate the cell metrics cache so cell_h re-measures from the new
        // font size / line height everywhere (single source of truth in
        // canvas_painting::measure_cell_metrics).
        self.cell_metrics_cache = None;
        self.shaped_line_cache = crate::canvas_cache::ShapedLineCache::new();
        cx.notify();
    }
    /// Scroll the active preview viewport by `dy_px` pixels using GPUI's
    /// negative-y offset convention (`offset().y` is `0.0` at the top and
    /// `-max_offset.height` at the bottom).
    ///
    /// `dy_px > 0.0` scrolls down (reveals lower content); `dy_px < 0.0`
    /// scrolls up. The result is clamped to `[-max.height, 0.0]`.
    ///
    /// If `max.height <= 0` (first frame before layout), still calls
    /// `cx.notify()` so the next frame re-measures and scrolling becomes
    /// active once the viewport has a size.
    pub(crate) fn scroll_preview_by(&mut self, dy_px: f32, cx: &mut Context<Self>) {
        let current = self.preview_scroll_handle.offset();
        let max = self.preview_scroll_handle.max_offset();
        // First-frame guard: if the scroll viewport hasn't been laid out yet,
        // max.height is 0.0. We still notify so the next frame picks up the
        // scroll once the viewport has a real size.
        if max.height <= gpui::px(0.0) {
            cx.notify();
            return;
        }
        let next_y =
            compute_scroll_offset(current.y.to_f64() as f32, max.height.to_f64() as f32, dy_px);
        self.preview_scroll_handle
            .set_offset(gpui::point(current.x, gpui::px(next_y)));
        cx.notify();
    }
    /// Scroll the active preview viewport to the top.
    pub(crate) fn scroll_preview_to_top(&mut self, cx: &mut Context<Self>) {
        self.preview_scroll_handle
            .set_offset(gpui::point(gpui::px(0.0), gpui::px(0.0)));
        cx.notify();
    }
    /// Scroll the active preview viewport to the bottom.
    pub(crate) fn scroll_preview_to_bottom(&mut self, cx: &mut Context<Self>) {
        let max = self.preview_scroll_handle.max_offset();
        self.preview_scroll_handle
            .set_offset(gpui::point(gpui::px(0.0), -max.height));
        cx.notify();
    }
}
/// Pure scroll-offset computation using GPUI's negative-y convention.
///
/// `current_y` is `0.0` at the top and `-max_y` at the bottom. `dy_down > 0.0`
/// means "scroll down (reveal lower content)". Result is clamped to
/// `[-max_y.abs(), 0.0]`.
pub fn compute_scroll_offset(current_y: f32, max_y: f32, dy_down: f32) -> f32 {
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
/// Compute the number of screen rows that fill the viewport with zero gap,
/// using strict `.floor()` so the bottom row is never half-clipped behind the
/// status bar. We subtract `TOP_PAD` plus a small 6px buffer so the last
/// painted row always has full cell height clearance above the status bar.
///
/// `chrome_h` is the total height of fixed chrome (tab bar + breadcrumb when
/// shown + status bar). `canvas_h = win_h - chrome_h`.
pub(crate) fn compute_screen_rows(canvas_h: f32, cell_h: f32) -> usize {
    let viewport_h = (canvas_h - crate::canvas_painting::TOP_PAD - 6.0).max(cell_h);
    ((viewport_h / cell_h).floor() as usize).max(1)
}
#[cfg(test)]
mod scroll_tests {
    use super::*;
    #[test]
    fn compute_scroll_offset_down_and_clamp() {
        assert_eq!(compute_scroll_offset(0.0, 500.0, 56.0), -56.0);
        assert_eq!(compute_scroll_offset(-480.0, 500.0, 56.0), -500.0);
    }
    #[test]
    fn compute_scroll_offset_up_and_clamp() {
        assert_eq!(compute_scroll_offset(-56.0, 500.0, -100.0), 0.0);
        assert_eq!(compute_scroll_offset(-200.0, 500.0, -50.0), -150.0);
    }
    #[test]
    fn screen_rows_never_exceeds_viewport() {
        // Chrome: tab bar 34 + breadcrumb 26 + status bar 26 (edge-to-edge, no outer padding).
        let chrome_h = crate::tab_bar::TAB_BAR_HEIGHT + 26.0 + crate::status_bar::STATUS_BAR_HEIGHT;
        let cell_h = 22.0;
        // 1080p: canvas = 1080 - 86 = 994, viewport = 994 - 8 - 6 = 980, rows = floor(980/22) = 44.
        let canvas_h = 1080.0 - chrome_h;
        let rows_1080 = compute_screen_rows(canvas_h, cell_h);
        let viewport_h = (canvas_h - crate::canvas_painting::TOP_PAD - 6.0).max(cell_h);
        // With .floor(), painted rows never exceed the viewport.
        assert!(
            (rows_1080 as f32) * cell_h <= viewport_h,
            "1080p rows exceed viewport: {rows_1080} rows x {cell_h} = {} > {}",
            rows_1080 as f32 * cell_h,
            viewport_h
        );
        // The leftover gap is less than one cell height.
        assert!(
            viewport_h - (rows_1080 as f32) * cell_h < cell_h,
            "1080p leftover gap >= one cell"
        );
        // 1440p yields at least as many rows.
        let canvas_h = 1440.0 - chrome_h;
        let rows_1440 = compute_screen_rows(canvas_h, cell_h);
        assert!(rows_1440 >= rows_1080);
        // Even a tiny viewport gets the minimum of 1 row.
        let canvas_h = 50.0 - chrome_h;
        assert_eq!(compute_screen_rows(canvas_h, cell_h), 1);
    }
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
}
