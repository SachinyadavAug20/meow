//! Left sidebar resizer sash rendered between the activity rail + sidebar and
//! the main panel.

use gpui::{Background, Context, Div, InteractiveElement, MouseButton, Styled, div, px};

use crate::theme::Theme;
use crate::tokens::RESIZER_HIT_W;
use crate::view::EditorView;

/// Render the left sidebar resizer sash, absolutely positioned at the right
/// edge of the sidebar (`44px` rail + `sidebar_width`). Dragging is driven by
/// the global mouse handlers in [`crate::view::view_mouse`].
///
/// Returns `None` when the sidebar is closed.
pub(crate) fn render_sidebar_resizer(
    sidebar_width: f32,
    dragging_sidebar: bool,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Option<Div> {
    if sidebar_width <= 0.0 {
        return None;
    }
    let sidebar_width = sidebar_width.clamp(180.0, 480.0);
    Some(
        div()
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            .left(px(sidebar_width + 44.0))
            .w(px(RESIZER_HIT_W))
            .bg(if dragging_sidebar {
                Background::from(gpui::rgb(theme.accent))
            } else {
                Background::from(gpui::rgb(theme.border_subtle))
            })
            .cursor_ew_resize()
            .flex_shrink_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, mut_cx| {
                    let bounds = window.bounds();
                    this.workbench.dragging_sidebar = true;
                    this.workbench.sidebar_drag_origin_x =
                        bounds.origin.x.to_f64() as f32 + sidebar_width + 44.0;
                    this.workbench.sidebar_drag_origin_w = sidebar_width;
                    mut_cx.stop_propagation();
                    mut_cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(move |this, _, window, mut_cx| {
                if !this.workbench.dragging_sidebar {
                    return;
                }
                let bounds = window.bounds();
                let mouse_x = bounds.origin.x.to_f64() as f32;
                let viewport_w = bounds.size.width.to_f64() as f32;
                // Keep the sidebar from dragging wider than the window allows:
                // reserve the 44px rail + a 260px minimum editor canvas.
                let max_w = (viewport_w - 44.0 - 260.0).max(180.0);
                let new_w = (this.workbench.sidebar_drag_origin_w
                    + (mouse_x - this.workbench.sidebar_drag_origin_x))
                    .clamp(180.0, max_w.min(480.0));
                this.workbench.sidebar_width = new_w;
                mut_cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, mut_cx| {
                    this.workbench.dragging_sidebar = false;
                    mut_cx.notify();
                }),
            ),
    )
}
