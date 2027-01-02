//! Cell metrics measurement for the editor view.
//!
//! Computes the active font's cell width/height once per frame and caches the
//! result so painted rows match the measured geometry.

use crate::breadcrumb::breadcrumbs_bar;
use crate::canvas::canvas_painting;
use crate::status_bar;
use crate::tabs::tab_bar;
use crate::view::EditorView;
use gpui::Window;

impl EditorView {
    /// Measure and cache the active font's cell metrics, storing them on the
    /// view. Returns `(cell_w, cell_h)`.
    pub(crate) fn compute_cell_metrics(&mut self, window: &mut Window) -> (f32, f32) {
        let font_size_bits = self.font_size.to_bits();
        let line_height_bits = self.line_height.to_bits();
        let key = (
            font_size_bits,
            self.theme.code_font.clone(),
            line_height_bits,
        );
        let (cell_w_measured, cell_h_measured) = match &self.cell_metrics_cache {
            Some((cached_key, (w, h))) if cached_key == &key => (*w, *h),
            _ => {
                let (w, h) = canvas_painting::measure_cell_metrics(
                    window,
                    &self.theme.code_font,
                    self.font_size,
                    self.line_height,
                );
                self.cell_metrics_cache = Some((key.clone(), (w, h)));
                (w, h)
            }
        };
        self.cell_w = cell_w_measured;
        self.cell_h = cell_h_measured;
        (cell_w_measured, cell_h_measured)
    }

    /// Compute the total chrome height (tab bar + breadcrumb + status bar).
    pub(crate) fn compute_chrome_h(&self) -> f32 {
        let breadcrumb_h = breadcrumbs_bar::breadcrumb_height(self);
        tab_bar::TAB_BAR_HEIGHT + breadcrumb_h + status_bar::STATUS_BAR_HEIGHT
    }
}
