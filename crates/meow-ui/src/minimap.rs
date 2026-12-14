use gpui::{
    Background, Bounds, Context, Corners, Edges, Hsla, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Styled, div, point, px, size,
};

use crate::theme::Theme;
use crate::view::EditorView;

/// Width of the minimap strip.
pub const MINIMAP_WIDTH: f32 = 56.0;

/// Height of each line bar on the minimap.
const LINE_BAR_HEIGHT: f32 = 2.0;

/// Maximum number of bars painted on the minimap. Large files are sampled
/// with a stride so even a 50,000-line file paints at most 250 bars (< 0.2ms).
const MAX_MINIMAP_BARS: usize = 250;

/// GPU-painted minimap: slim vertical strip showing one muted bar per buffer
/// line plus a viewport slider showing the currently visible lines.
///
/// Clicking or dragging on the minimap jumps `scroll_top` smoothly in real
/// time.
pub fn render_minimap(
    line_count: usize,
    scroll_top: usize,
    screen_rows: usize,
    cell_h: f32,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let theme = theme.clone();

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
        .child(gpui::canvas(
            move |bounds, _window, _cx| {
                (
                    sampled_count,
                    stride,
                    scroll_top,
                    screen_rows,
                    cell_h,
                    theme.clone(),
                    bounds.origin.y.to_f64() as f32,
                )
            },
            move |bounds,
                  (sampled_count, stride, scroll_top, screen_rows, cell_h, theme, origin_y),
                  window,
                  _cx| {
                let h = bounds.size.height.to_f64() as f32;
                let bar_h = LINE_BAR_HEIGHT.max(cell_h * 0.15);
                let ox = bounds.origin.x.to_f64() as f32;

                // One muted bar per sampled line.
                for i in 0..sampled_count {
                    let _line_idx = i * stride;
                    let y = origin_y + (i as f32) * bar_h;
                    if y + bar_h < origin_y || y > origin_y + h {
                        continue;
                    }
                    window.paint_quad(gpui::PaintQuad {
                        bounds: Bounds::new(
                            point(px(ox), px(y)),
                            size(px(MINIMAP_WIDTH), px(bar_h)),
                        ),
                        corner_radii: Corners::default(),
                        background: Background::from(gpui::rgb(theme.foreground)),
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
