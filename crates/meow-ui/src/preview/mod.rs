pub mod binary;
pub mod image;
pub mod image_helpers;
pub mod markdown;
pub mod markdown_blocks_ui;
pub mod markdown_code_tables;
pub mod markdown_images;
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

use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};
use meow_core::buffer_kind::{BufferKind, PreviewMode};

/// A reusable, zero-panic error card shown inside a preview viewport when a
/// buffer cannot be rendered (corrupt image, invalid Mermaid, unparseable
/// Markdown, missing PDF tooling, etc.).
///
/// Styled in the active theme: `bg_panel` surface, `1px` `border_subtle`
/// border, an accent-tinted title badge, a clear detail line, and a note that
/// `Code` mode remains editable so the user can still view/raw-edit the
/// source. Never panics and never calls `unwrap`/`expect`.
pub(crate) fn render_preview_error(theme: &crate::theme::Theme, title: &str, detail: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .flex_1()
                .min_h_0()
                .gap(px(12.0))
                .px(px(18.0))
                .py(px(18.0))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded(gpui::px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .bg(Background::from(gpui::rgb(theme.accent)))
                        .rounded(gpui::px(4.0))
                        .px(px(8.0))
                        .py(px(2.0))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(gpui::rgb(theme.background))
                        .child("preview error"),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(detail.to_string()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Switch to [Code] mode to view or edit the raw source."),
                ),
        )
}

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
