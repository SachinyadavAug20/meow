//! Split panel and Luna dock layout for the editor view.
//!
//! When Luna is open, the code editor and Luna dock share the workspace in a
//! sharp 50/50 split with a 1px divider. When closed, the editor takes 100%.

use gpui::{Background, Context, IntoElement, ParentElement, Styled, Window, div, px};

use crate::theme::Theme;
use crate::view::EditorView;

impl EditorView {
    /// Render the main content area: either a vertical split (editor |
    /// secondary pane), a 50/50 editor/Luna split, or just the editor —
    /// depending on split mode, Luna open state, and Zen Mode.
    pub(crate) fn render_main_panel(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
        theme: &Theme,
        main_panel_content: impl IntoElement,
    ) -> impl IntoElement {
        if self.split.enabled && !self.luna_ui.luna_open {
            // Vertical split: primary canvas (left) | 1px divider |
            // secondary pane (right), each flex_1 for a sharp 50/50 split.
            // Only active when Luna is closed; when Luna is open she owns
            // the right half of the screen instead.
            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_h_0()
                .h_full()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .h_full()
                        .child(main_panel_content),
                )
                .child(
                    div()
                        .w(px(1.0))
                        .flex_shrink_0()
                        .bg(Background::from(gpui::rgb(theme.border_subtle))),
                )
                .child(
                    // Secondary pane placeholder — renders the secondary buffer
                    // when vertical split is active. Rendered as a simple div
                    // here; the full implementation lives in the editor's split
                    // state machinery.
                    div().flex_1().min_w_0(),
                )
        } else if self.luna_ui.luna_open {
            // Code panel | 1px divider | Luna dock — sharp 50/50 split.
            let code_focused = self.editor_has_focus();
            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_h_0()
                .h_full()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .h_full()
                        // 2px top focus bar: accent when editor has focus,
                        // subtle border_subtle otherwise.
                        .child(div().h(px(2.0)).flex_shrink_0().bg(if code_focused {
                            Background::from(gpui::rgb(theme.accent))
                        } else {
                            Background::from(gpui::rgb(theme.border_subtle))
                        }))
                        .child(div().child(main_panel_content).flex_1().min_w_0().min_h_0()),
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
            // Luna is closed and split is disabled: the editor fills 100% of
            // the available width. The wrapper must have .flex_1() so it is not
            // squeezed to ~300px by sibling divs in the parent flex_row.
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
