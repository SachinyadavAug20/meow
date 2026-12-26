//! Split panel and Luna dock layout for the editor view.
//!
//! Supports either a 50/50 vertical editor split (primary pane | secondary
//! pane), a 50/50 editor/Luna split, or a single full-width editor pane.

mod pane;

use gpui::{
    Background, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    Window, div, px,
};

use crate::theme::Theme;
use crate::view::EditorView;

impl EditorView {
    /// Render the main content area: vertical editor split, editor/Luna
    /// split, or full-width editor.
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
                                .child(main_panel_content),
                        ),
                )
                .child(
                    div()
                        .w(px(1.0))
                        .flex_shrink_0()
                        .bg(Background::from(gpui::rgb(theme.border_subtle))),
                )
                .child(secondary)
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
                .child(main_panel_content)
        }
    }
}

/// 2px top focus bar: `theme.accent` when active, `theme.border_subtle` otherwise.
fn focus_bar(active: bool, theme: &Theme) -> gpui::Div {
    div().h(px(2.0)).flex_shrink_0().bg(if active {
        Background::from(gpui::rgb(theme.accent))
    } else {
        Background::from(gpui::rgb(theme.border_subtle))
    })
}
