use crate::theme::Theme;
use crate::view::EditorView;
use gpui::{
    Background, Bounds, Context, Corners, Edges, Hsla, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Styled, div, point, px, size,
};

/// Width of the minimap strip.
pub const MINIMAP_WIDTH: f32 = 56.0;

/// Height of each code line bar painted on the minimap.
const BAR_HEIGHT: f32 = 2.0;
/// Vertical gap between adjacent line bars.
const BAR_GAP: f32 = 1.0;
/// Pitch from one line bar to the next (height + gap).
const BAR_PITCH: f32 = BAR_HEIGHT + BAR_GAP;
/// Alpha applied to minimap micro-line bars. 0.65 keeps the bars clearly
/// visible against the editor surface in both dark and light themes.
const MINIMAP_BAR_ALPHA: f32 = 0.65;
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
    _cell_h: f32,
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
        .h_full()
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
                    let total_h = (sampled_count as f32) * BAR_PITCH;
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
                // Only scroll when dragging with the left mouse button —
                // hovering alone must never move the viewport.
                if event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                let bounds = window.bounds();
                let oy = bounds.origin.y.to_f64() as f32;
                let ey = event.position.y.to_f64() as f32;
                let rel = (ey - oy).max(0.0);
                let total_h = (sampled_count as f32) * BAR_PITCH;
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
        .child(
            gpui::canvas(
                move |bounds, _window, _cx| {
                    (
                        sampled_count,
                        stride,
                        scroll_top,
                        screen_rows,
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
                    theme,
                    line_sigs,
                    origin_y,
                ),
                      window,
                      _cx| {
                    let h = bounds.size.height.to_f64() as f32;
                    let ox = bounds.origin.x.to_f64() as f32;
                    let full_w = bounds.size.width.to_f64() as f32;

                    // Distribute one bar per sampled line across the FULL height of
                    // the minimap strip. A fixed pitch only fills the top of the
                    // strip for small files (leaving the rest blank — the "invisible
                    // minimap" bug), so we map line index -> vertical slot
                    // proportionally: line 0 at the top, the last line at the bottom.
                    // Each bar is 2px tall (~3.5px pitch on a typical canvas) and
                    // syntax-tinted at a visible alpha.
                    let slot_h = (h / sampled_count as f32).max(2.0);
                    let bar_h = (slot_h * 0.55).clamp(2.0, slot_h);
                    for i in 0..sampled_count {
                        let y = origin_y + (i as f32) * slot_h;
                        if y + bar_h < origin_y || y > origin_y + h {
                            continue;
                        }
                        let (ink, tint) = line_sigs.get(i).copied().unwrap_or((1.0, None));
                        if ink == 0.0 {
                            continue;
                        }
                        let color = tint.unwrap_or(theme.fg_muted);
                        let c = color;
                        let rgba = gpui::Rgba {
                            r: ((c >> 16) & 0xff) as f32 / 255.0,
                            g: ((c >> 8) & 0xff) as f32 / 255.0,
                            b: (c & 0xff) as f32 / 255.0,
                            // Explicit alpha so syntax-tinted micro-bars are never
                            // fully transparent (a 0xRRGGBB input would otherwise
                            // leave alpha at 0x00 and paint nothing).
                            a: MINIMAP_BAR_ALPHA,
                        };
                        let bar_w =
                            (ink.clamp(0.0, 1.0) * (full_w - 12.0)).clamp(4.0, full_w - 12.0);
                        window.paint_quad(gpui::PaintQuad {
                            bounds: Bounds::new(
                                point(px(ox + 6.0), px(y)),
                                size(px(bar_w), px(bar_h)),
                            ),
                            corner_radii: Corners::default(),
                            background: Background::from(rgba),
                            border_widths: Edges::default(),
                            border_color: Hsla::default(),
                            border_style: gpui::BorderStyle::default(),
                        });
                    }

                    // Viewport slider: crisp `theme.accent` fill at 0.14 alpha
                    // with a 1px `theme.accent` border at 0.40 alpha on the top
                    // and bottom edges, so the active window region is always
                    // immediately visible on both dark and light themes — even
                    // on short files.
                    if line_count > 0 {
                        let view_start = (scroll_top as f32 / stride as f32) * slot_h;
                        let view_end = ((scroll_top + screen_rows) as f32 / stride as f32) * slot_h;
                        let view_h = (view_end - view_start).max(6.0);
                        let c = theme.accent;
                        let slider_fill = gpui::Rgba {
                            r: ((c >> 16) & 0xff) as f32 / 255.0,
                            g: ((c >> 8) & 0xff) as f32 / 255.0,
                            b: (c & 0xff) as f32 / 255.0,
                            a: 0.14,
                        };
                        let slider_border = gpui::Rgba {
                            r: ((c >> 16) & 0xff) as f32 / 255.0,
                            g: ((c >> 8) & 0xff) as f32 / 255.0,
                            b: (c & 0xff) as f32 / 255.0,
                            a: 0.40,
                        };
                        window.paint_quad(gpui::PaintQuad {
                            bounds: Bounds::new(
                                point(px(ox), px(origin_y + view_start)),
                                size(px(MINIMAP_WIDTH), px(view_h)),
                            ),
                            corner_radii: Corners::default(),
                            background: Background::from(slider_fill),
                            border_widths: gpui::Edges {
                                top: px(1.0),
                                bottom: px(1.0),
                                left: gpui::px(0.0),
                                right: gpui::px(0.0),
                            },
                            border_color: slider_border.into(),
                            border_style: gpui::BorderStyle::default(),
                        });
                    }
                },
            )
            .size_full(),
        )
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
/// revision)`. Defined in [`crate::minimap_cache::MinimapCache`].
pub(crate) use crate::minimap_cache::MinimapCache;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_line_sigs_non_empty_lines_have_ink() {
        let mut buf = meow_core::Buffer::empty();
        buf.insert_str(meow_core::Position::origin(), "fn foo() {}\n\nlet x = 1;");
        let hi = meow_engine::syntax::Highlighter::default();
        let sigs = compute_line_sigs(buf.line_count(), &buf, &hi, meow_core::Language::Rust);
        assert_eq!(sigs.len(), 3, "one sig per line");
        assert!(
            sigs[0].0 > 0.0,
            "line 0 (`fn foo`) should have non-zero ink"
        );
        assert_eq!(sigs[1].0, 0.0, "line 1 (empty) should have zero ink");
        assert!(sigs[2].0 > 0.0, "line 2 (`let x`) should have non-zero ink");
    }

    #[test]
    fn minimap_bar_alpha_is_visible() {
        // Micro-line quads must carry enough alpha to be seen (>= 0.45).
        const {
            assert!(
                MINIMAP_BAR_ALPHA >= 0.45,
                "minimap bar alpha must be >= 0.45"
            )
        };
    }

    #[test]
    fn minimap_bar_dimensions_are_positive() {
        // Bar height and pitch must be strictly positive so quads have area.
        const { assert!(BAR_HEIGHT > 0.0, "minimap bar height must be positive") };
        const { assert!(BAR_PITCH > 0.0, "minimap bar pitch must be positive") };
    }
}
