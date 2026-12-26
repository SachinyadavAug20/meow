//! Source Control sidebar UI (`Ctrl+Shift+G`).
//!
//! Sharp `0px` grid, same 248px width as the Explorer sidebar. Renders the
//! git branch header, commit message box (primary Commit + secondary Draft
//! with Luna), and scrollable STAGED / CHANGES file lists or a clean empty
//! state when there are zero changes.

mod commit_box;

use crate::{
    git_sidebar_rows::render_git_section,
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use commit_box::render_commit_box;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

impl EditorView {
    /// Render the Source Control sidebar panel.
    pub(crate) fn render_git_sidebar(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        if !self.git_sidebar.open {
            return div();
        }
        let sidebar_focused = self.focus_stack.top() == crate::focus_stack::UiLayer::GitCommit
            || self.git_sidebar.focused_commit;
        let blink_on = sidebar_focused && self.luna_ui.composer_blink_on;
        let commit_input = self.git_sidebar.commit_input.clone();
        let snapshot = self.git_sidebar.snapshot.clone();
        let loading = self.git_sidebar.loading;
        let error = self.git_sidebar.error.clone();
        let branch_label = if snapshot.branch.is_empty() {
            "HEAD".to_string()
        } else {
            snapshot.branch.clone()
        };

        let header = div()
            .h(px(30.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(SPACE_MD))
            .px(px(SPACE_MD))
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .border_b_1()
            .border_color(gpui::rgb(theme.border_strong))
            .child(
                div()
                    .text_size(px(TEXT_CHROME))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child("SOURCE CONTROL"),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_MD))
                    .child(
                        div()
                            .h(px(16.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .px(px(4.0))
                            .text_size(px(TEXT_MICRO))
                            .font_weight(FontWeight::BOLD)
                            .text_color(gpui::rgb(theme.accent_fg()))
                            .bg(Background::from(gpui::rgb(theme.accent)))
                            .rounded_none()
                            .child(branch_label),
                    )
                    .child(
                        div()
                            .h(px(20.0))
                            .w(px(20.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(theme.fg_primary))
                            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                            .border_1()
                            .border_color(gpui::rgb(theme.border_strong))
                            .rounded_none()
                            .cursor_pointer()
                            .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
                            .child("↻")
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, mut_cx| {
                                    this.refresh_git_snapshot(mut_cx);
                                    mut_cx.stop_propagation();
                                }),
                            ),
                    ),
            );

        let commit_box = render_commit_box(
            theme,
            cx,
            sidebar_focused,
            blink_on,
            &commit_input,
            !snapshot.staged.is_empty(),
        );

        let has_changes = !snapshot.staged.is_empty() || !snapshot.unstaged.is_empty();
        let body = if has_changes {
            let sections: Vec<Div> = vec![
                render_git_section(
                    theme,
                    cx,
                    self,
                    format!("STAGED ({})", snapshot.staged.len()),
                    &snapshot.staged,
                    true,
                ),
                render_git_section(
                    theme,
                    cx,
                    self,
                    format!("CHANGES ({})", snapshot.unstaged.len()),
                    &snapshot.unstaged,
                    false,
                ),
            ];
            div()
                .id("git-file-list")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.git_sidebar.scroll)
                .bg(Background::from(gpui::rgb(theme.background)))
                .text_size(px(TEXT_CHROME))
                .children(sections)
        } else {
            let empty_text = if loading {
                "Refreshing status…".to_string()
            } else if let Some(e) = &error {
                format!("Error: {e}")
            } else {
                "Working tree clean".to_string()
            };
            div()
                .id("git-file-list")
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .p(px(SPACE_MD))
                .bg(Background::from(gpui::rgb(theme.background)))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(if error.is_some() {
                    theme.error
                } else {
                    theme.fg_muted
                }))
                .child(empty_text)
        };

        div()
            .w(px(crate::tokens::SIDEBAR_W))
            .h_full()
            .flex_shrink_0()
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_l_1()
            .border_r_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .rounded_none()
            .overflow_hidden()
            .flex()
            .flex_col()
            .min_h_0()
            .child(header)
            .child(commit_box)
            .child(body)
    }
}
