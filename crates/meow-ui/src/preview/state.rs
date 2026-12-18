use meow_core::buffer_kind::{BufferKind, PreviewMode};

/// Background style for transparent-image inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BgMode {
    #[default]
    Checker,
    Dark,
    Light,
}

/// Persistent state for a preview tab: zoom, fit, background, and code/preview
/// split mode. Owned by `EditorView` and shared with the preview components.
#[derive(Debug, Clone)]
pub struct PreviewState {
    pub kind: BufferKind,
    pub mode: PreviewMode,
    pub zoom: f32,
    pub fit: bool,
    pub bg: BgMode,
}

impl PreviewState {
    pub fn new(kind: BufferKind) -> Self {
        Self {
            kind,
            mode: PreviewMode::Code,
            zoom: 1.0,
            fit: true,
            bg: BgMode::Checker,
        }
    }

    pub fn clamp_zoom(&mut self) {
        self.zoom = self.zoom.clamp(0.25, 4.0);
    }

    /// Discrete zoom stops matching Figma/Zed. Advancing past the last stop
    /// clamps at 4.0; stepping below the first clamps at 0.25.
    const ZOOM_STEPS: &[f32] = &[0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0];

    pub fn zoom_in(&mut self) {
        self.fit = false;
        if let Some(&next) = Self::ZOOM_STEPS
            .iter()
            .find(|&&step| step > self.zoom + 0.001)
        {
            self.zoom = next;
        } else {
            self.zoom = 4.0;
        }
    }

    pub fn zoom_out(&mut self) {
        self.fit = false;
        if let Some(&prev) = Self::ZOOM_STEPS
            .iter()
            .rev()
            .find(|&&step| step < self.zoom - 0.001)
        {
            self.zoom = prev;
        } else {
            self.zoom = 0.25;
        }
    }

    pub fn zoom_reset(&mut self) {
        self.zoom = 1.0;
        self.fit = false;
    }

    pub fn toggle_fit(&mut self) {
        self.fit = !self.fit;
        if self.fit {
            self.zoom = 1.0;
        }
    }

    pub fn cycle_bg(&mut self) {
        self.bg = match self.bg {
            BgMode::Checker => BgMode::Dark,
            BgMode::Dark => BgMode::Light,
            BgMode::Light => BgMode::Checker,
        };
    }

    pub fn cycle_mode(&mut self) {
        self.mode = match self.mode {
            PreviewMode::Code => PreviewMode::Preview,
            PreviewMode::Preview => PreviewMode::Split,
            PreviewMode::Split => PreviewMode::Code,
        };
    }

    pub fn zoom_percent(&self) -> usize {
        (self.zoom * 100.0).round() as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_state_defaults() {
        let s = PreviewState::new(BufferKind::Image);
        assert_eq!(s.kind, BufferKind::Image);
        assert_eq!(s.mode, PreviewMode::Code);
        assert_eq!(s.zoom, 1.0);
        assert!(s.fit);
        assert_eq!(s.bg, BgMode::Checker);
        assert_eq!(s.zoom_percent(), 100);
    }

    #[test]
    fn preview_state_zoom_toggles_off_fit() {
        let mut s = PreviewState::new(BufferKind::Svg);
        assert!(s.fit);
        s.zoom_in();
        assert!(!s.fit);
        s.zoom_out();
        assert!(!s.fit);
        s.zoom_reset();
        assert!(!s.fit);
    }

    #[test]
    fn zoom_in_increases_from_100_to_125() {
        let mut s = PreviewState::new(BufferKind::Image);
        assert_eq!(s.zoom, 1.0);
        assert!(s.fit);
        s.zoom_in();
        assert_eq!(s.zoom, 1.25);
        assert!(!s.fit);
        s.zoom_in();
        assert_eq!(s.zoom, 1.5);
        s.zoom_in();
        assert_eq!(s.zoom, 2.0);
        s.zoom_in();
        assert_eq!(s.zoom, 3.0);
        s.zoom_in();
        assert_eq!(s.zoom, 4.0);
        // Clamped at the top stop.
        s.zoom_in();
        assert_eq!(s.zoom, 4.0);
        assert!(!s.fit);
    }

    #[test]
    fn zoom_out_decreases_from_100_to_75() {
        let mut s = PreviewState::new(BufferKind::Image);
        assert_eq!(s.zoom, 1.0);
        assert!(s.fit);
        s.zoom_out();
        assert_eq!(s.zoom, 0.75);
        assert!(!s.fit);
        s.zoom_out();
        assert_eq!(s.zoom, 0.5);
        s.zoom_out();
        assert_eq!(s.zoom, 0.25);
        // Clamped at the bottom stop.
        s.zoom_out();
        assert_eq!(s.zoom, 0.25);
        assert!(!s.fit);
    }

    #[test]
    fn preview_state_zoom_clamps() {
        let mut s = PreviewState::new(BufferKind::Image);
        s.zoom = 10.0;
        s.clamp_zoom();
        assert_eq!(s.zoom, 4.0);
        s.zoom = 0.01;
        s.clamp_zoom();
        assert_eq!(s.zoom, 0.25);
    }

    #[test]
    fn preview_state_zoom_percent_reflects_zoom() {
        let mut s = PreviewState::new(BufferKind::Image);
        assert_eq!(s.zoom_percent(), 100);
        s.zoom = 2.5;
        assert_eq!(s.zoom_percent(), 250);
    }

    #[test]
    fn preview_state_cycle_bg() {
        let mut s = PreviewState::new(BufferKind::Image);
        assert_eq!(s.bg, BgMode::Checker);
        s.cycle_bg();
        assert_eq!(s.bg, BgMode::Dark);
        s.cycle_bg();
        assert_eq!(s.bg, BgMode::Light);
        s.cycle_bg();
        assert_eq!(s.bg, BgMode::Checker);
    }

    #[test]
    fn preview_state_cycle_mode_covers_all_three() {
        let mut s = PreviewState::new(BufferKind::Markdown);
        assert_eq!(s.mode, PreviewMode::Code);
        s.cycle_mode();
        assert_eq!(s.mode, PreviewMode::Preview);
        s.cycle_mode();
        assert_eq!(s.mode, PreviewMode::Split);
        s.cycle_mode();
        assert_eq!(s.mode, PreviewMode::Code);
    }

    #[test]
    fn preview_state_fit_toggle() {
        let mut s = PreviewState::new(BufferKind::Pdf);
        assert!(s.fit);
        s.fit = !s.fit;
        assert!(!s.fit);
        s.fit = !s.fit;
        assert!(s.fit);
    }
}
