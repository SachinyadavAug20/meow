//! Bottom drawer top-edge resizer sash.
//!
//! A 1px visual line on a 4px hit target, floated just above the drawer's top
//! edge. Highlights to `theme.accent` while hovered/dragged. Dragging is
//! driven by the global mouse move/up handlers in [`crate::view::view_mouse`].

use gpui::{Background, Context, Div, InteractiveElement, MouseButton, Stateful, Styled, div, px};

use crate::runner_state::RunnerState;
use crate::theme::Theme;
use crate::tokens::{BOTTOM_DRAWER_MAX_H, BOTTOM_DRAWER_MIN_H, RESIZER_HIT_W, RESIZER_VISUAL_W};
use crate::view::EditorView;

/// Render the bottom drawer resizer sash positioned just above the drawer.
///
/// `drawer_h` is the drawer's current height (already clamped). `left_offset`
/// is the screen x where the drawer content begins (right of the rail /
/// sidebar / git sidebar).
pub(crate) fn render_drawer_resizer(
    left_offset: f32,
    drawer_h: f32,
    runner: &RunnerState,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Stateful<Div> {
    let mut resizer = div()
        .id("bottom-drawer-resizer")
        .absolute()
        .left(px(left_offset))
        .right(px(0.0))
        .bottom(px(26.0 + drawer_h))
        .h(px(RESIZER_VISUAL_W))
        .min_h(px(RESIZER_HIT_W))
        .bg(if runner.dragging_drawer {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.border_subtle))
        })
        .cursor_row_resize() // vertical drag handle: resize the drawer's height
        .flex_shrink_0();
    resizer.interactivity().on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, _, window, mut_cx| {
            let bounds = window.bounds();
            this.runner.dragging_drawer = true;
            this.runner.drawer_drag_origin_y = bounds.origin.y.to_f64() as f32 + drawer_h;
            this.runner.drawer_drag_origin_h = drawer_h;
            mut_cx.stop_propagation();
            mut_cx.notify();
        }),
    );
    resizer
        .interactivity()
        .on_mouse_move(cx.listener(move |this, _, window, mut_cx| {
            if !this.runner.dragging_drawer {
                return;
            }
            let bounds = window.bounds();
            let mouse_y = bounds.origin.y.to_f64() as f32;
            let viewport_h = bounds.size.height.to_f64() as f32;
            let chrome_h = crate::tokens::TAB_BAR_H + crate::tokens::STATUS_BAR_H;
            let max_h = (viewport_h - chrome_h - 140.0).max(BOTTOM_DRAWER_MIN_H);
            let new_h = (this.runner.drawer_drag_origin_h
                + (this.runner.drawer_drag_origin_y - mouse_y))
                .clamp(BOTTOM_DRAWER_MIN_H, max_h.min(BOTTOM_DRAWER_MAX_H));
            this.runner.drawer_height = new_h;
            mut_cx.notify();
        }));
    resizer.interactivity().on_mouse_up(
        MouseButton::Left,
        cx.listener(|this, _, _, mut_cx| {
            this.runner.dragging_drawer = false;
            mut_cx.notify();
        }),
    );
    resizer
}
