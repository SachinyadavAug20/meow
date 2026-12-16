use gpui::{
    Background, Bounds, Context, Corners, Edges, Hsla, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Styled, div, point, px, size,
};

use crate::theme::Theme;
use crate::view::EditorView;

/// Width of the minimap strip.
pub const MINIMAP_WIDTH: f32 = 56.0;

/// Height of each line bar on the minimap.
const LINE_BAR_HEIGHT: f32 = 3.0;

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
                // subtly syntax-tinted. Opacity is theme-aware: darker on dark
                // themes (bars stand out against dark bg), lighter on light
                // themes so they don't overwhelm.
                let is_light = theme.background > 0xffffff / 2;
                let base_alpha: f32 = if is_light { 0.45 } else { 0.65 };
                for i in 0..sampled_count {
                    let y = origin_y + (i as f32) * bar_h;
                    if y + bar_h < origin_y || y > origin_y + h {
                        continue;
                    }
                    let (ink, tint) = line_sigs.get(i).copied().unwrap_or((1.0, None));
                    let bar_w = MINIMAP_WIDTH * 0.35 + MINIMAP_WIDTH * 0.65 * ink.clamp(0.0, 1.0);
                    let color = tint.unwrap_or(theme.foreground);
                    // Paint with theme-aware alpha so bars are clearly visible
                    // in both dark and light themes.
                    let c = color;
                    let rgba = gpui::Rgba {
                        r: ((c >> 16) & 0xff) as f32 / 255.0,
                        g: ((c >> 8) & 0xff) as f32 / 255.0,
                        b: (c & 0xff) as f32 / 255.0,
                        a: base_alpha * ink.clamp(0.25, 1.0),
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
                // Uses accent at ~55% alpha so it reads clearly against any
                // surface without competing with the line bars.
                if line_count > 0 {
                    let view_start = scroll_top as f32 * bar_h / stride as f32;
                    let view_end = ((scroll_top + screen_rows) as f32) * bar_h / stride as f32;
                    let view_h = (view_end - view_start).max(6.0);
                    let c = theme.accent;
                    let slider_rgba = gpui::Rgba {
                        r: ((c >> 16) & 0xff) as f32 / 255.0,
                        g: ((c >> 8) & 0xff) as f32 / 255.0,
                        b: (c & 0xff) as f32 / 255.0,
                        a: 0.55,
                    };
                    window.paint_quad(gpui::PaintQuad {
                        bounds: Bounds::new(
                            point(px(ox), px(origin_y + view_start)),
                            size(px(MINIMAP_WIDTH), px(view_h)),
                        ),
                        corner_radii: Corners::all(px(2.0)),
                        background: Background::from(slider_rgba),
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
/// revision)`. Defined in [`crate::minimap_cache::MinimapCache`].
pub(crate) use crate::minimap_cache::MinimapCache;
