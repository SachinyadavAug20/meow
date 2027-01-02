//! Split panel and Luna dock layout for the editor view.
//!
//! Supports either a vertical editor split (primary pane | secondary pane)
//! sized by [`SplitState::split_ratio`] with a draggable resizer sash, a
//! 50/50 editor/Luna split, or a single full-width editor pane.

pub mod disk_conflict_banner;
mod pane;

use gpui::prelude::*;
use gpui::{
    Background, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    Window, div, px,
};

use crate::theme::Theme;
use crate::tokens::RESIZER_HIT_W;
use crate::view::EditorView;

impl EditorView {
    /// Render the main content area: vertical editor split, editor/Luna
    /// split, or full-width editor.
    ///
    /// When a vertical editor split is active, the primary and secondary panes
    /// are sized by [`SplitState::split_ratio`] (default 50/50, clamped to
    /// `[25%, 75%]`) and separated by a draggable `1px` visual / `4px` hit
    /// target resizer sash. Dragging updates the ratio live and persists it
    /// with session state.
    pub(crate) fn render_main_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &Theme,
        main_panel_content: impl IntoElement,
    ) -> impl IntoElement {
        if self.split.enabled && !self.luna_ui.luna_open {
            let left_focused = self.editor_has_focus();
            let secondary = self.render_secondary_pane(window, cx, theme);
            let win_w = self.canvas_width;
            let sidebar_w = if self.session.workspace.sidebar_open {
                crate::sidebar::SIDEBAR_WIDTH + 6.0
            } else {
                0.0
            };
            let editor_w = (win_w - 44.0 - sidebar_w).max(80.0);
            let left_w = (editor_w * self.split.primary_ratio()).max(40.0);
            // Remember the resizer's screen x so drag deltas can be resolved in
            // `handle_mouse_move` (rail 44 + sidebar + left pane width).
            self.workbench.split_resizer_x = 44.0 + sidebar_w + left_w;
            let right_w = (editor_w - left_w - RESIZER_HIT_W).max(40.0);
            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .h_full()
                .child(
                    div()
                        .w(px(left_w))
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .min_h_0()
                        .h_full()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, mut_cx| {
                                this.focus_editor_pane();
                                mut_cx.notify();
                            }),
                        )
                        .child(focus_bar(left_focused, theme))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .min_h_0()
                                .when_some(
                                    self.render_disk_conflict_banner(theme, cx),
                                    |col, banner| col.child(banner),
                                )
                                .child(main_panel_content),
                        ),
                )
                .child(self.render_split_resizer(cx, theme, true))
                .child(
                    div()
                        .w(px(right_w))
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .min_h_0()
                        .h_full()
                        .child(secondary),
                )
        } else if self.luna_ui.luna_open {
            let code_focused = self.editor_has_focus();
            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .h_full()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .h_full()
                        .child(focus_bar(code_focused, theme))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .min_h_0()
                                .when_some(
                                    self.render_disk_conflict_banner(theme, cx),
                                    |col, banner| col.child(banner),
                                )
                                .child(main_panel_content),
                        ),
                )
                .child(
                    div()
                        .w(px(1.0))
                        .flex_shrink_0()
                        .bg(Background::from(gpui::rgb(theme.border_subtle))),
                )
                .child(
                    crate::luna::render_luna_dock(self, cx, theme)
                        .flex_1()
                        .min_w(px(360.0))
                        .h_full(),
                )
        } else {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .h_full()
                .when_some(
                    self.render_disk_conflict_banner(theme, cx),
                    |col, banner| col.child(banner),
                )
                .child(main_panel_content)
        }
    }

    /// Draggable split-pane resizer sash: `1px` visual stripe with a `4px`
    /// hit target, shown between the primary and secondary split panes.
    ///
    /// Click+drag horizontally adjusts [`SplitState::split_ratio`]; the sash
    /// highlights on hover and while dragging. The resizer is only interactive
    /// when the split is enabled.
    fn render_split_resizer(
        &mut self,
        cx: &mut Context<Self>,
        theme: &Theme,
        is_split: bool,
    ) -> impl IntoElement {
        let dragging = self.workbench.split_drag_origin.is_some();
        let hover = self.workbench.hovered_split_resizer;
        let active = dragging || hover;
        div()
            .id("split-resizer")
            .w(px(RESIZER_HIT_W))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .bg(if active {
                Background::from(gpui::rgb(theme.accent))
            } else {
                Background::from(gpui::rgb(theme.border_subtle))
            })
            .cursor_col_resize() // horizontal drag handle: adjust split column width
            .rounded_none()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, mut_cx| {
                    if is_split {
                        mut_cx.stop_propagation();
                    }
                    this.workbench.split_drag_origin = Some(this.split.primary_ratio());
                    this.workbench.hovered_split_resizer = false;
                    mut_cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, mut_cx| {
                    if this.workbench.split_drag_origin.is_some() {
                        this.workbench.split_drag_origin = None;
                        this.workbench.hovered_split_resizer = false;
                        mut_cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, _, _, mut_cx| {
                this.workbench.hovered_split_resizer = true;
                mut_cx.notify();
            }))
    }
}

/// 1px top focus hairline: `theme.accent` when active, `theme.border_subtle` otherwise.
fn focus_bar(active: bool, theme: &Theme) -> gpui::Div {
    div().h(px(1.0)).flex_shrink_0().bg(if active {
        Background::from(gpui::rgb(theme.accent))
    } else {
        Background::from(gpui::rgb(theme.border_subtle))
    })
}
