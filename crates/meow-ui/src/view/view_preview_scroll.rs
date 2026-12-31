//! Preview scrolling for EditorView — wheel handling, zoom, and preview
//! viewport scroll handle manipulation. Kept separate from `view_scroll.rs`
//! to stay under the 300 LOC cap.

use crate::view::EditorView;
use crate::view::view_mouse_math::canvas_contains_pure;
use gpui::{Context, Window};
use meow_core::buffer_kind::{BufferKind, PreviewMode};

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
        // Vertical scroll — only scroll the code canvas when the pointer is
        // over the primary or secondary editor canvas (so scrolling Luna chat,
        // sidebars, or modals never scrolls the editor behind them).
        if delta.y.to_f64().abs() < 1.0 {
            return;
        }
        let px = event.position.x.to_f64() as f32;
        let py = event.position.y.to_f64() as f32;
        let sec_hb = self.secondary_canvas_hitbox.get();
        if self.split.enabled && !self.luna_ui.luna_open && canvas_contains_pure(sec_hb, px, py) {
            let max_sec = self
                .split
                .secondary_buffer_idx
                .and_then(|i| self.session.workspace.buffers.get(i))
                .map(|b| b.line_count().saturating_sub(1))
                .unwrap_or(0);
            self.split.secondary_scroll_row = self
                .split
                .secondary_scroll_row
                .saturating_add_signed(if delta.y.to_f64() > 0.0 { 3 } else { -3 })
                .min(max_sec);
            cx.notify();
            return;
        }
        let hb = self.canvas_hitbox.get();
        if !canvas_contains_pure(hb, px, py) {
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
        self.shaped_line_cache = crate::canvas::canvas_cache::ShapedLineCache::new();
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
        let next_y = crate::view::view_scroll::compute_scroll_offset(
            current.y.to_f64() as f32,
            max.height.to_f64() as f32,
            dy_px,
        );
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
