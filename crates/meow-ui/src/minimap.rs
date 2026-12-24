use crate::minimap_layout::{
    BAR_HEIGHT, MAX_MINIMAP_BARS, MINIMAP_BAR_ALPHA, MINIMAP_WIDTH, compute_stride, slot_height,
    viewport_slider_bounds, y_to_scroll_top,
};
use crate::theme::Theme;
use crate::view::EditorView;
use gpui::{
    Background, Bounds, Context, Corners, Edges, Hsla, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Rgba, Styled, div, point, px, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// Re-export `LineSig` so `minimap_cache` can keep importing `crate::minimap::LineSig`.
pub(crate) use crate::minimap_layout::LineSig;

/// Single-entry cache of minimap line signatures, keyed by `(buffer_id,
/// revision)`. Defined in [`crate::minimap_cache::MinimapCache`].
pub(crate) use crate::minimap_cache::MinimapCache;

/// GPU-painted minimap: slim vertical strip showing one indented bar per
/// sampled buffer line (width/opacity proportional to code density, subtly
/// syntax-tinted, with an indentation offset) plus a viewport slider showing
/// the currently visible lines.
///
/// Clicking or dragging on the minimap jumps `scroll_top` in real time, using
/// the minimap canvas's *own* painted `(origin_y, canvas_h)` — never
/// `window.bounds().origin.y`.
pub(crate) fn render_minimap(
    line_count: usize,
    scroll_top: usize,
    screen_rows: usize,
    cursor_line: usize,
    line_sigs: &[LineSig],
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let theme = theme.clone();
    let line_sigs_owned: Vec<LineSig> = line_sigs.to_vec();
    let stride = compute_stride(line_count, MAX_MINIMAP_BARS);
    let sampled_count = line_count.div_ceil(stride);
    // The minimap canvas's own painted (origin_y, canvas_h), written every
    // frame by the canvas closure and read by the mouse handlers.
    let minimap_origin = Rc::new(Cell::new((0.0f32, 0.0f32)));
    let minimap_origin_paint = minimap_origin.clone();
    let minimap_origin_down = minimap_origin.clone();
    let minimap_origin_move = minimap_origin.clone();

    let accent = theme.accent;

    div()
        .id("minimap")
        .w(px(MINIMAP_WIDTH))
        .h_full()
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .cursor_pointer()
        .rounded_none()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(
                move |_this: &mut EditorView, event: &gpui::MouseDownEvent, _window, cx| {
                    let (origin_y, canvas_h) = minimap_origin_down.get();
                    let ey = event.position.y.to_f64() as f32;
                    let rel = (ey - origin_y).max(0.0);
                    let slot_h = slot_height(canvas_h, sampled_count);
                    _this.session.workspace.scroll_top =
                        y_to_scroll_top(rel, line_count, screen_rows, stride, slot_h);
                    cx.notify();
                },
            ),
        )
        .on_mouse_move(cx.listener(
            move |_this: &mut EditorView, event: &gpui::MouseMoveEvent, _window, cx| {
                if event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                let (origin_y, canvas_h) = minimap_origin_move.get();
                let ey = event.position.y.to_f64() as f32;
                let rel = (ey - origin_y).max(0.0);
                let slot_h = slot_height(canvas_h, sampled_count);
                _this.session.workspace.scroll_top =
                    y_to_scroll_top(rel, line_count, screen_rows, stride, slot_h);
                cx.notify();
            },
        ))
        .child(
            gpui::canvas(
                move |bounds, _window, _cx| {
                    let origin_y = bounds.origin.y.to_f64() as f32;
                    let h = bounds.size.height.to_f64() as f32;
                    minimap_origin_paint.set((origin_y, h));
                    (
                        sampled_count,
                        stride,
                        scroll_top,
                        screen_rows,
                        theme.clone(),
                        line_sigs_owned.clone(),
                        origin_y,
                        h,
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
                    canvas_h,
                ),
                      window,
                      _cx| {
                    minimap_origin.set((origin_y, canvas_h));
                    let ox = bounds.origin.x.to_f64() as f32;
                    let full_w = bounds.size.width.to_f64() as f32;
                    let slot_h = slot_height(canvas_h, sampled_count);
                    // 5px side padding; bars live in the inner strip.
                    let pad = 5.0;
                    let usable_w = (full_w - 2.0 * pad).max(1.0);
                    let max_w = usable_w;

                    // One indented bar per sampled line.
                    for i in 0..sampled_count {
                        let y = origin_y + (i as f32) * slot_h;
                        if y + 1.0 < origin_y || y > origin_y + canvas_h {
                            continue;
                        }
                        let sig = line_sigs.get(i).copied().unwrap_or(LineSig {
                            indent: 0.0,
                            width: 0.0,
                            tint_kind: None,
                        });
                        if sig.width <= 0.0 {
                            continue;
                        }
                        let color = sig
                            .tint_kind
                            .map(|k| theme.syntax_color(k))
                            .unwrap_or(theme.fg_muted);
                        let c = color;
                        let rgba = Rgba {
                            r: ((c >> 16) & 0xff) as f32 / 255.0,
                            g: ((c >> 8) & 0xff) as f32 / 255.0,
                            b: (c & 0xff) as f32 / 255.0,
                            a: MINIMAP_BAR_ALPHA,
                        };
                        let bar_x = ox + pad + sig.indent * usable_w;
                        let mut bar_w = (sig.width * usable_w).clamp(2.0, max_w);
                        // Never paint past the right edge of the strip.
                        let right_limit = ox + pad + usable_w;
                        bar_w = bar_w.min((right_limit - bar_x).max(0.0));
                        if bar_w < 2.0 {
                            continue;
                        }
                        let bar_h = (slot_h * 0.65).clamp(1.0, BAR_HEIGHT);
                        window.paint_quad(gpui::PaintQuad {
                            bounds: Bounds::new(
                                point(px(bar_x), px(y)),
                                size(px(bar_w), px(bar_h)),
                            ),
                            corner_radii: Corners::default(),
                            background: Background::from(rgba),
                            border_widths: Edges::default(),
                            border_color: Hsla::default(),
                            border_style: gpui::BorderStyle::default(),
                        });
                    }

                    // Viewport slider: theme.accent fill at 0.12 alpha with a
                    // 1px theme.accent border at 0.45 alpha on top/bottom.
                    if line_count > 0 {
                        let (slider_y, slider_h) = viewport_slider_bounds(
                            line_count,
                            scroll_top,
                            screen_rows,
                            stride,
                            slot_h,
                            canvas_h,
                        );
                        let c = accent;
                        let slider_fill = Rgba {
                            r: ((c >> 16) & 0xff) as f32 / 255.0,
                            g: ((c >> 8) & 0xff) as f32 / 255.0,
                            b: (c & 0xff) as f32 / 255.0,
                            a: 0.12,
                        };
                        let slider_border = Rgba {
                            r: ((c >> 16) & 0xff) as f32 / 255.0,
                            g: ((c >> 8) & 0xff) as f32 / 255.0,
                            b: (c & 0xff) as f32 / 255.0,
                            a: 0.45,
                        };
                        window.paint_quad(gpui::PaintQuad {
                            bounds: Bounds::new(
                                point(px(ox), px(origin_y + slider_y)),
                                size(px(MINIMAP_WIDTH), px(slider_h)),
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

                    // Crisp 1px horizontal theme.accent (0.85 alpha) cursor-line
                    // tick at the cursor line's slot.
                    if line_count > 0 {
                        let cursor_slot = (cursor_line as f32 / stride as f32) * slot_h;
                        let tick_y = origin_y + cursor_slot;
                        if tick_y >= origin_y && tick_y <= origin_y + canvas_h {
                            let c = accent;
                            let tick = Rgba {
                                r: ((c >> 16) & 0xff) as f32 / 255.0,
                                g: ((c >> 8) & 0xff) as f32 / 255.0,
                                b: (c & 0xff) as f32 / 255.0,
                                a: 0.85,
                            };
                            window.paint_quad(gpui::PaintQuad {
                                bounds: Bounds::new(
                                    point(px(ox), px(tick_y)),
                                    size(px(MINIMAP_WIDTH), px(1.0)),
                                ),
                                corner_radii: Corners::default(),
                                background: Background::from(tick),
                                border_widths: Edges::default(),
                                border_color: Hsla::default(),
                                border_style: gpui::BorderStyle::default(),
                            });
                        }
                    }
                },
            )
            .size_full(),
        )
}
