use crate::view::EditorView;
use gpui::{Context, Window};

impl EditorView {
    /// Handle a scroll wheel event on the editor canvas.
    ///
    /// Shift + wheel (or x delta) scrolls horizontally; plain wheel scrolls
    /// vertically.
    pub(crate) fn handle_scroll_wheel(
        &mut self,
        event: &gpui::ScrollWheelEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let delta = event.delta.pixel_delta(gpui::px(14.0));
        let shift = event.modifiers.shift;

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
}
