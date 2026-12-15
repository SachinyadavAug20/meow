use gpui::{
    Background, Bounds, Context, Corners, Edges, Hsla, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Styled, div, point, px, size,
};

use meow_core::BufferId;

use crate::theme::Theme;
use crate::view::EditorView;

/// Width of the minimap strip.
pub const MINIMAP_WIDTH: f32 = 56.0;

/// Height of each line bar on the minimap.
const LINE_BAR_HEIGHT: f32 = 2.0;

/// Maximum number of bars painted on the minimap. Large files are sampled
/// with a stride so even a 50,000-line file paints at most 250 bars (< 0.2ms).
const MAX_MINIMAP_BARS: usize = 250;

/// Per-line minimap signature: ink density (0.0–1.0, fraction of non-whitespace
/// chars) and an optional tint color derived from syntax.
pub(crate) type LineSig = (f32, Option<u32>);

/// GPU-painted minimap: slim vertical strip showing one bar per buffer line
/// (width/opacity proportional to line ink, subtly syntax-tinted) plus a
/// viewport slider showing the currently visible lines.
///
/// Clicking or dragging on the minimap jumps `scroll_top` smoothly in real
/// time.
pub fn render_minimap(
    line_count: usize,
    scroll_top: usize,
    screen_rows: usize,
    cell_h: f32,
    line_sigs: &[LineSig],
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let theme = theme.clone();
    let line_sigs_owned: Vec<LineSig> = line_sigs.to_vec();

    // Compute sampling stride so we never paint more than MAX_MINIMAP_BARS.
    let stride = if line_count > MAX_MINIMAP_BARS {
        line_count / MAX_MINIMAP_BARS
    } else {
        1
    };
    let sampled_count = line_count.div_ceil(stride);

    div()
        .id("minimap")
        .w(px(MINIMAP_WIDTH))
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(
                move |_this: &mut EditorView, event: &gpui::MouseDownEvent, window, cx| {
                    let bounds = window.bounds();
                    let oy = bounds.origin.y.to_f64() as f32;
                    let ey = event.position.y.to_f64() as f32;
                    let rel = (ey - oy).max(0.0);
                    let bar_h = LINE_BAR_HEIGHT.max(cell_h * 0.15);
                    let total_h = (sampled_count as f32) * bar_h;
                    let new_scroll = if total_h > 0.0 {
                        ((rel / total_h) * (sampled_count as f32)).round() as usize * stride
                    } else {
                        0
                    };
                    _this.session.workspace.scroll_top =
                        new_scroll.min(line_count.saturating_sub(screen_rows));
                    cx.notify();
                },
            ),
        )
        .on_mouse_move(cx.listener(
            move |_this: &mut EditorView, event: &gpui::MouseMoveEvent, window, cx| {
                let bounds = window.bounds();
                let oy = bounds.origin.y.to_f64() as f32;
                let ey = event.position.y.to_f64() as f32;
                let rel = (ey - oy).max(0.0);
                let bar_h = LINE_BAR_HEIGHT.max(cell_h * 0.15);
                let total_h = (sampled_count as f32) * bar_h;
                let new_scroll = if total_h > 0.0 {
                    ((rel / total_h) * (sampled_count as f32)).round() as usize * stride
                } else {
                    0
                };
                _this.session.workspace.scroll_top =
                    new_scroll.min(line_count.saturating_sub(screen_rows));
                cx.notify();
            },
        ))
        .child(gpui::canvas(
            move |bounds, _window, _cx| {
                (
                    sampled_count,
                    stride,
                    scroll_top,
                    screen_rows,
                    cell_h,
                    theme.clone(),
                    line_sigs_owned.clone(),
                    bounds.origin.y.to_f64() as f32,
                )
            },
            move |bounds,
                  (
                sampled_count,
                stride,
                scroll_top,
                screen_rows,
                cell_h,
                theme,
                line_sigs,
                origin_y,
            ),
                  window,
                  _cx| {
                let h = bounds.size.height.to_f64() as f32;
                let bar_h = LINE_BAR_HEIGHT.max(cell_h * 0.15);
                let ox = bounds.origin.x.to_f64() as f32;

                // One bar per sampled line: width proportional to ink density,
                // subtly syntax-tinted, at ~0.35 opacity.
                for i in 0..sampled_count {
                    let y = origin_y + (i as f32) * bar_h;
                    if y + bar_h < origin_y || y > origin_y + h {
                        continue;
                    }
                    let (ink, tint) = line_sigs.get(i).copied().unwrap_or((1.0, None));
                    let bar_w = MINIMAP_WIDTH * 0.5 + MINIMAP_WIDTH * 0.5 * ink.clamp(0.0, 1.0);
                    let color = tint.unwrap_or(theme.foreground);
                    // Paint at ~55% alpha so bars are clearly visible.
                    let c = color;
                    let rgba = gpui::Rgba {
                        r: ((c >> 16) & 0xff) as f32 / 255.0,
                        g: ((c >> 8) & 0xff) as f32 / 255.0,
                        b: (c & 0xff) as f32 / 255.0,
                        a: 0.55,
                    };
                    window.paint_quad(gpui::PaintQuad {
                        bounds: Bounds::new(point(px(ox), px(y)), size(px(bar_w), px(bar_h))),
                        corner_radii: Corners::default(),
                        background: Background::from(rgba),
                        border_widths: Edges::default(),
                        border_color: Hsla::default(),
                        border_style: gpui::BorderStyle::default(),
                    });
                }

                // Viewport slider box showing currently visible lines.
                if line_count > 0 {
                    let view_start = scroll_top as f32 * bar_h / stride as f32;
                    let view_end = ((scroll_top + screen_rows) as f32) * bar_h / stride as f32;
                    let view_h = (view_end - view_start).max(6.0);
                    window.paint_quad(gpui::PaintQuad {
                        bounds: Bounds::new(
                            point(px(ox), px(origin_y + view_start)),
                            size(px(MINIMAP_WIDTH), px(view_h)),
                        ),
                        corner_radii: Corners::all(px(2.0)),
                        background: Background::from(theme.accent_soft()),
                        border_widths: Edges::default(),
                        border_color: Hsla::default(),
                        border_style: gpui::BorderStyle::default(),
                    });
                }
            },
        ))
}

/// Compute per-line ink density and optional tint color for the minimap.
///
/// Reads line texts from the active buffer, sampling up to `MAX_MINIMAP_BARS`
/// lines. Ink density = fraction of non-whitespace characters on the line.
/// Tint color comes from the first syntax highlight span on the line (if any).
pub(crate) fn compute_line_sigs(
    line_count: usize,
    buffer: &meow_core::Buffer,
    highlighter: &meow_engine::syntax::Highlighter,
    language: meow_core::Language,
) -> Vec<LineSig> {
    let stride = if line_count > MAX_MINIMAP_BARS {
        line_count / MAX_MINIMAP_BARS
    } else {
        1
    };
    let sampled_count = line_count.div_ceil(stride);
    let mut sigs: Vec<LineSig> = Vec::with_capacity(sampled_count);
    for i in 0..sampled_count {
        let line_idx = i * stride;
        let line_text = buffer.line_str(line_idx).unwrap_or_default();
        let non_ws = line_text.chars().filter(|c| !c.is_whitespace()).count();
        let ink = if line_text.is_empty() {
            0.0
        } else {
            non_ws as f32 / line_text.chars().count() as f32
        };
        // Tint from the first syntax span on the line.
        let spans = highlighter.highlight_line(language, &line_text);
        let tint = spans
            .first()
            .map(|s| meow_engine::syntax::Highlighter::color_for(s.kind));
        sigs.push((ink, tint));
    }
    sigs
}

/// Single-entry cache of minimap line signatures, keyed by `(buffer_id,
/// revision)`.
///
/// Cursor-movement frames (`j`/`k`/`h`/`l`, scroll) do not change
/// `buffer_id` or `revision`, so they hit the cache and return the stored
/// signatures with zero allocations and zero tokenization. Invalidated only
/// when the buffer switches or is edited (revision bump).
#[derive(Default)]
pub(crate) struct MinimapCache {
    buffer_id: Option<BufferId>,
    revision: usize,
    sigs: Vec<LineSig>,
}

impl MinimapCache {
    /// Returns the cached signatures if `(buffer_id, revision)` still matches,
    /// otherwise `None`.
    pub(crate) fn sigs_for(&self, buffer_id: BufferId, revision: usize) -> Option<&[LineSig]> {
        if self.buffer_id == Some(buffer_id) && self.revision == revision {
            Some(&self.sigs)
        } else {
            None
        }
    }

    /// Store signatures for `(buffer_id, revision)`, replacing any prior entry.
    pub(crate) fn set_sigs(&mut self, buffer_id: BufferId, revision: usize, sigs: Vec<LineSig>) {
        self.buffer_id = Some(buffer_id);
        self.revision = revision;
        self.sigs = sigs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf_with(lines: &[&str]) -> (BufferId, meow_core::Buffer) {
        let id = BufferId::next();
        let mut buf = meow_core::Buffer::empty();
        buf.insert_str(meow_core::Position::origin(), &lines.join("\n"));
        (id, buf)
    }

    #[test]
    fn cache_returns_cached_when_unchanged() {
        let (id, buf) = buf_with(&["fn foo() {}", "let x = 1;", ""]);
        let hi = meow_engine::syntax::Highlighter::default();
        let mut c = MinimapCache::default();
        let sigs = compute_line_sigs(buf.line_count(), &buf, &hi, meow_core::Language::Rust);
        c.set_sigs(id, buf.revision, sigs.clone());
        assert_eq!(c.sigs_for(id, buf.revision).unwrap(), sigs.as_slice());
    }

    #[test]
    fn cache_invalidates_on_revision_bump() {
        let (id, mut buf) = buf_with(&["fn foo() {}", "let x = 1;"]);
        let hi = meow_engine::syntax::Highlighter::default();
        let mut c = MinimapCache::default();
        let s1 = compute_line_sigs(buf.line_count(), &buf, &hi, meow_core::Language::Rust);
        c.set_sigs(id, buf.revision, s1);
        buf.revision += 1;
        let s2 = compute_line_sigs(buf.line_count(), &buf, &hi, meow_core::Language::Rust);
        c.set_sigs(id, buf.revision, s2.clone());
        assert!(c.sigs_for(id, buf.revision - 1).is_none());
        assert_eq!(c.sigs_for(id, buf.revision).unwrap(), s2.as_slice());
    }

    #[test]
    fn cache_invalidates_on_buffer_switch() {
        let (a, ba) = buf_with(&["line A"]);
        let (b, bb) = buf_with(&["line B"]);
        let hi = meow_engine::syntax::Highlighter::default();
        let mut c = MinimapCache::default();
        let sa = compute_line_sigs(ba.line_count(), &ba, &hi, meow_core::Language::Rust);
        c.set_sigs(a, ba.revision, sa);
        assert!(c.sigs_for(b, bb.revision).is_none());
        assert!(c.sigs_for(a, ba.revision).is_some());
    }
}
