//! Source Control sidebar UI (`Ctrl+Shift+G`).
//!
//! Sharp `0px` grid, same 248px width as the Explorer sidebar. Renders the
//! git branch header, commit message box (primary Commit + secondary Draft
//! with Luna), and scrollable STAGED / CHANGES file lists with stage/unstage
//! micro-buttons.

use crate::{
    git_sidebar_rows::render_git_section,
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::prelude::*;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};

impl EditorView {
    /// Render the Source Control sidebar panel.
    ///
    /// Returns an empty `Div` when the sidebar is closed. Same width as the
    /// Explorer sidebar (`SIDEBAR_W = 248px`) so both can stack side by side
    /// without layout shift.
    pub(crate) fn render_git_sidebar(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        if !self.git_sidebar.open {
            return div();
        }
        // Clone snapshot data up front so we can pass `self` mutably to
        // section/row renderers without a borrow conflict.
        let sidebar_focused = self.git_sidebar.focused_commit;
        let commit_input = self.git_sidebar.commit_input.clone();
        let snapshot = self.git_sidebar.snapshot.clone();
        let loading = self.git_sidebar.loading;
        let error = self.git_sidebar.error.clone();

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
                            .child(snapshot.branch.clone()),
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

        // Commit box: message input + Commit (primary) + Draft with Luna (secondary).
        let commit_box = div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(SPACE_MD))
            .px(px(SPACE_MD))
            .py(px(SPACE_MD))
            .bg(if sidebar_focused {
                Background::from(gpui::rgb(theme.bg_elevated))
            } else {
                Background::from(gpui::rgb(theme.bg_panel))
            })
            .border_1()
            .border_color(if sidebar_focused {
                gpui::rgb(theme.border_active)
            } else {
                gpui::rgb(theme.border_strong)
            })
            .rounded_none()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(TEXT_MICRO))
                            .text_color(gpui::rgb(theme.fg_muted))
                            .child("Commit message"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(theme.fg_primary))
                            .bg(Background::from(gpui::rgb(theme.bg_panel)))
                            .border_1()
                            .border_color(gpui::rgb(theme.border_strong))
                            .rounded_none()
                            .child(if commit_input.is_empty() {
                                "Type a commit message…".to_string()
                            } else {
                                commit_input.clone()
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, mut_cx| {
                                    this.git_sidebar.focused_commit = true;
                                    mut_cx.stop_propagation();
                                    mut_cx.notify();
                                }),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(SPACE_MD))
                    .child(
                        // Primary Commit CTA: theme.accent fill + accent_fg text.
                        div()
                            .h(px(22.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .px(px(SPACE_MD))
                            .text_size(px(TEXT_CHROME))
                            .font_weight(FontWeight::BOLD)
                            .text_color(gpui::rgb(theme.accent_fg()))
                            .bg(
                                if !snapshot.staged.is_empty() && !commit_input.trim().is_empty() {
                                    gpui::rgb(theme.accent)
                                } else {
                                    gpui::rgb(theme.bg_elevated)
                                },
                            )
                            .border_1()
                            .border_color(gpui::rgb(theme.border_strong))
                            .rounded_none()
                            .cursor_pointer()
                            .child("Commit")
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, mut_cx| {
                                    this.git_commit_local(mut_cx);
                                    mut_cx.stop_propagation();
                                }),
                            ),
                    )
                    .child(
                        // Secondary Draft with Luna: fg_primary on bg_elevated +
                        // 1px border_strong.
                        div()
                            .h(px(22.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .px(px(SPACE_MD))
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(theme.fg_primary))
                            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                            .border_1()
                            .border_color(gpui::rgb(theme.border_strong))
                            .rounded_none()
                            .cursor_pointer()
                            .child("Draft with Luna")
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, mut_cx| {
                                    this.draft_commit_with_luna(mut_cx);
                                    mut_cx.stop_propagation();
                                }),
                            ),
                    ),
            );

        // File sections: STAGED / CHANGES.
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

        let body = div()
            .id("git-file-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.git_sidebar.scroll)
            .bg(Background::from(gpui::rgb(theme.background)))
            .text_size(px(TEXT_CHROME))
            .children(sections);

        // Loading / error overlay text.
        let status = if loading {
            Some("Loading…".to_string())
        } else if let Some(e) = &error {
            Some(format!("Error: {e}"))
        } else if snapshot.staged.is_empty() && snapshot.unstaged.is_empty() {
            Some("Working tree clean".to_string())
        } else {
            None
        };
        let status_div = status.map(|text| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_1()
                .min_h_0()
                .p(px(SPACE_MD))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(text)
        });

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
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(body)
                    .child(if let Some(sd) = status_div { sd } else { div() }),
            )
    }
}
