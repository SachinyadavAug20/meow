pub mod binary;
pub mod image;
pub mod image_helpers;
pub mod markdown;
pub mod markdown_render;
pub mod mermaid;
pub mod mermaid_class;
pub mod mermaid_flowchart;
pub mod mermaid_parse;
pub mod mermaid_parse_class;
pub mod mermaid_parse_flowchart;
pub mod mermaid_parse_sequence;
pub mod mermaid_sequence;
pub mod pdf;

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

    pub fn zoom_in(&mut self) {
        self.zoom = (self.zoom * 1.25).round() / 1.0;
        self.zoom = self.zoom.clamp(0.25, 4.0);
        self.fit = false;
    }

    pub fn zoom_out(&mut self) {
        self.zoom = (self.zoom * 0.8).round() / 1.0;
        self.zoom = self.zoom.clamp(0.25, 4.0);
        self.fit = false;
    }

    pub fn zoom_reset(&mut self) {
        self.zoom = 1.0;
        self.fit = false;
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

const PREVIEW_TOOLBAR_H: f32 = 36.0;

pub fn preview_toolbar_height() -> f32 {
    PREVIEW_TOOLBAR_H
}
