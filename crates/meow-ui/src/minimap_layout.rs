//! Pure minimap geometry: line signatures, stride/slot math, and viewport
//! slider bounds. Zero `gpui` — easily unit-tested.

use meow_core::{Language, TokenKind};
use meow_engine::syntax::Highlighter;

/// Per-line minimap signature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LineSig {
    /// Leading indentation in visual columns / 80, clamped to 0.0..=0.70
    /// (a tab counts as 4 columns).
    pub indent: f32,
    /// 0.0 for blank lines, else (trimmed visual columns / 80).clamp(0.025, 1.0).
    pub width: f32,
    /// Optional syntax tint token kind, resolved to a theme color at paint
    /// time so the minimap follows the active theme without cache
    /// invalidation on theme change.
    pub tint_kind: Option<TokenKind>,
}

/// Width of the minimap strip in px.
pub(crate) const MINIMAP_WIDTH: f32 = 68.0;
/// Height of each code line bar painted on the minimap.
pub(crate) const BAR_HEIGHT: f32 = 2.0;
/// Vertical pitch from one line bar to the next.
pub(crate) const BAR_PITCH: f32 = 3.0;
/// Maximum number of bars painted on the minimap (keeps sampling bounded).
pub(crate) const MAX_MINIMAP_BARS: usize = 300;
/// Alpha applied to minimap micro-line bars.
pub(crate) const MINIMAP_BAR_ALPHA: f32 = 0.42;

/// Columns a tab advances.
const TAB_COLS: f32 = 4.0;
/// Normalization divisor for indent / width ratios.
const COLS_NORM: f32 = 80.0;
/// Clamp for the indent ratio.
const INDENT_MAX: f32 = 0.70;
/// Minimum width ratio so even a single-char line paints a visible sliver.
const WIDTH_MIN: f32 = 0.025;

/// Visual column width of a string, treating a tab as `TAB_COLS` columns.
fn visual_cols(s: &str) -> f32 {
    s.chars()
        .map(|c| if c == '\t' { TAB_COLS } else { 1.0 })
        .sum()
}

/// Compute per-line minimap signatures, sampling at most `MAX_MINIMAP_BARS`
/// lines via a stride.
pub(crate) fn compute_line_sigs(
    line_count: usize,
    buffer: &meow_core::Buffer,
    highlighter: &Highlighter,
    language: Language,
) -> Vec<LineSig> {
    let stride = compute_stride(line_count, MAX_MINIMAP_BARS);
    let sampled_count = line_count.div_ceil(stride);
    let mut sigs: Vec<LineSig> = Vec::with_capacity(sampled_count);
    for i in 0..sampled_count {
        let line_idx = i * stride;
        let line_text = buffer.line_str(line_idx).unwrap_or_default();
        let trimmed = line_text.trim();
        let leading_cols: f32 = line_text
            .chars()
            .take_while(|c| c.is_whitespace())
            .map(|c| if c == '\t' { TAB_COLS } else { 1.0 })
            .sum();
        let indent = (leading_cols / COLS_NORM).clamp(0.0, INDENT_MAX);
        let width = if trimmed.is_empty() {
            0.0
        } else {
            (visual_cols(trimmed) / COLS_NORM).clamp(WIDTH_MIN, 1.0)
        };
        let spans = highlighter.highlight_line(language, &line_text);
        let tint_kind = spans.first().map(|s| s.kind);
        sigs.push(LineSig {
            indent,
            width,
            tint_kind,
        });
    }
    sigs
}

/// Sampling stride so `sampled_count = line_count.div_ceil(stride) <= max_bars`
/// always (fixes the 499-line overflow on a 700px window).
pub(crate) fn compute_stride(line_count: usize, max_bars: usize) -> usize {
    line_count.div_ceil(max_bars.max(1)).max(1)
}

/// Slot height per sampled bar: top-anchored on short files, never overflows
/// on long files.
pub(crate) fn slot_height(canvas_h: f32, sampled_count: usize) -> f32 {
    (canvas_h / sampled_count.max(1) as f32).clamp(1.0, BAR_PITCH)
}

/// Viewport slider bounds `(y, h)` clamped strictly inside `[0.0, canvas_h]`
/// with a minimum height of 12.0.
pub(crate) fn viewport_slider_bounds(
    line_count: usize,
    scroll_top: usize,
    screen_rows: usize,
    stride: usize,
    slot_h: f32,
    canvas_h: f32,
) -> (f32, f32) {
    if line_count == 0 {
        return (0.0, 12.0);
    }
    let view_start = (scroll_top as f32 / stride as f32) * slot_h;
    let view_end = ((scroll_top + screen_rows) as f32 / stride as f32) * slot_h;
    let mut view_h = (view_end - view_start).max(12.0);
    let mut y = view_start;
    if y < 0.0 {
        y = 0.0;
    }
    if y + view_h > canvas_h {
        view_h = (canvas_h - y).max(12.0);
    }
    if y + view_h > canvas_h {
        y = (canvas_h - view_h).max(0.0);
    }
    (y, view_h)
}

/// Convert a click's relative Y to a `scroll_top` that centers the viewport on
/// the clicked line, clamped to `0..=line_count.saturating_sub(screen_rows)`.
pub(crate) fn y_to_scroll_top(
    rel_y: f32,
    line_count: usize,
    screen_rows: usize,
    stride: usize,
    slot_h: f32,
) -> usize {
    if line_count == 0 {
        return 0;
    }
    let sampled_line = (rel_y / slot_h).floor() as usize * stride;
    let center = sampled_line.saturating_sub(screen_rows / 2);
    let max_scroll = line_count.saturating_sub(screen_rows);
    center.min(max_scroll)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf_with(lines: &[&str]) -> meow_core::Buffer {
        let mut buf = meow_core::Buffer::empty();
        buf.insert_str(meow_core::Position::origin(), &lines.join("\n"));
        buf
    }

    #[test]
    fn compute_stride_keeps_sampled_under_max() {
        // 499 lines with max 300 -> stride 2, sampled 250 <= 300 (no overflow).
        assert_eq!(compute_stride(499, 300), 2);
        assert_eq!(499usize.div_ceil(2), 250);
        // Small file -> stride 1.
        assert_eq!(compute_stride(10, 300), 1);
        // Exactly at max.
        assert_eq!(compute_stride(300, 300), 1);
        // One over max -> stride 2.
        assert_eq!(compute_stride(301, 300), 2);
    }

    #[test]
    fn slot_height_top_anchored_and_bounded() {
        // Short file: canvas_h / sampled == BAR_PITCH exactly.
        assert!((slot_height(300.0, 100) - 3.0).abs() < f32::EPSILON);
        // Long file: never exceeds BAR_PITCH (700/100 = 7.0 clamped to 3.0).
        assert!((slot_height(700.0, 100) - 3.0).abs() < f32::EPSILON);
        // Tiny canvas -> min 1.0.
        assert!((slot_height(2.0, 100) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn viewport_slider_bounds_clamped_inside_canvas() {
        let hb = |line_count: usize, scroll_top: usize, screen_rows: usize| {
            viewport_slider_bounds(line_count, scroll_top, screen_rows, 1, 3.0, 300.0)
        };
        let (y, h) = hb(100, 0, 30);
        assert!(y >= 0.0);
        assert!(y + h <= 300.0);
        assert!(h >= 12.0);
        // Near the bottom: clamped so it doesn't overflow canvas_h.
        let (y, h) = hb(100, 75, 30);
        assert!(y + h <= 300.0);
        assert!(h >= 12.0);
    }

    #[test]
    fn y_to_scroll_top_clamps() {
        assert_eq!(y_to_scroll_top(0.0, 100, 30, 1, 3.0), 0);
        // Near the bottom: clamped to max_scroll = 100 - 30 = 70.
        assert_eq!(y_to_scroll_top(300.0, 100, 30, 1, 3.0), 70);
    }

    #[test]
    fn compute_line_sigs_indent_and_width() {
        let buf = buf_with(&["fn foo() {}", "\tlet x = 1;", "        indented", "", "}"]);
        let hi = Highlighter::default();
        let sigs = compute_line_sigs(buf.line_count(), &buf, &hi, Language::Rust);
        assert_eq!(sigs.len(), 5, "one sig per line");
        // Blank line -> width 0.
        assert!(
            (sigs[3].width - 0.0).abs() < f32::EPSILON,
            "blank line width 0"
        );
        // `}` single char -> narrow width <= 0.05.
        assert!(
            sigs[4].width <= 0.05,
            "single-char `}}` line should be narrow, got {}",
            sigs[4].width
        );
        // Indented line (8 spaces) -> indent 0.1 > 0.08.
        assert!(sigs[2].indent > 0.08, "indented line indent > 0.08");
        // Tab line -> indent > 0.
        assert!(sigs[1].indent > 0.0, "tab-indented line has indent");
    }
}
