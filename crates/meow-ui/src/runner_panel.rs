//! Lightweight bottom Command Runner drawer (`Ctrl+\``).
//!
//! Executes a shell command on a background OS thread via plain
//! `std::process::Command` (zero PTY bloat) and streams stdout+stderr lines
//! into the active runner tab's scrollable monospace output pane. The header
//! holds a compact multi-tab strip (`+ New Tab`, per-tab status dot, `×`
//! close, always keeping at least one tab). Preset chips (Check, Test, Git
//! Status), Stop while running, Clear, and a primary "Send to Luna" CTA that
//! attaches the last 80 output lines to the Luna composer.

use gpui::prelude::*;
use gpui::{Background, Context, Div, InteractiveElement, ParentElement, Styled, div, font, px};

use crate::runner::tasks_panel;
use crate::runner_buttons::{
    clear_button, close_button, render_runner_input_row, send_to_luna_button, stop_button,
};
use crate::runner_state::BottomDrawerTab;
use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::EditorView;

impl EditorView {
    /// Render the bottom Command Runner drawer.
    ///
    /// Sharp `0px` corners, `h(px(220.0))`, `bg_panel`, `border_t_1
    /// border_strong`. A compact runner-tab strip sits in the header with an
    /// active-tab underline/accent, a per-tab status dot
    /// (`Running` / `Exit 0` / `Exit N`), `+ New Tab` (capped at 8), and `×`
    /// close (always keeping at least one tab). The body shows the active
    /// tab's ANSI-parsed output with clickable `file:line[:col]` links.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_runner_drawer(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let diag_count = BottomDrawerTab::diagnostic_count(self);
        let has_errors = BottomDrawerTab::has_errors(self);
        let tab_color = if has_errors {
            theme.error
        } else if diag_count > 0 {
            theme.warning
        } else {
            theme.fg_muted
        };

        let active = self.runner.active_tab();
        let status_text = active
            .map(|t| t.status_text())
            .unwrap_or_else(|| "Idle".to_string());
        let status_color = if active.is_some_and(|t| t.running) {
            theme.accent
        } else if active.is_some_and(|t| t.exit_status == Some(0) || t.exit_status.is_none()) {
            theme.success
        } else {
            theme.error
        };
        let running = active.is_some_and(|t| t.running);
        let output_lines = active.map(|t| t.output_lines.clone()).unwrap_or_default();
        let scroll_handle = active
            .map(|t| t.scroll.clone())
            .unwrap_or_else(|| self.runner.tabs[0].scroll.clone());

        // Header tab bar: runner tab strip + status + actions.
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
            .child(self.runner_tab_strip(theme, cx))
            .child(div().flex_1())
            .child(
                div()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(tab_color))
                    .child(if diag_count == 0 {
                        "No problems".to_string()
                    } else if has_errors {
                        format!("{diag_count} problems")
                    } else {
                        format!("{diag_count} warnings")
                    }),
            )
            .child(
                div()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(status_color))
                    .child(status_text),
            )
            .child(send_to_luna_button(self, theme, cx))
            .child(if running {
                stop_button(theme, cx)
            } else {
                div()
            })
            .child(clear_button(theme, cx))
            .child(tasks_panel::tasks_button(self, theme, cx))
            .child(close_button(theme, cx));

        let body = match self.runner.tab {
            BottomDrawerTab::Runner => {
                let output = div()
                    .id("runner-output")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&scroll_handle)
                    .bg(Background::from(gpui::rgb(theme.background)))
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .font(font(theme.code_font.clone()))
                    .p(px(SPACE_MD))
                    .children(output_lines.iter().enumerate().map(|(i, line)| {
                        crate::runner::link_parser::render_runner_output_line(
                            self, theme, cx, i, line,
                        )
                    }));
                let input_row = render_runner_input_row(self, theme, cx);
                let tasks_panel = if self.runner.tasks_open {
                    Some(tasks_panel::render_runner_tasks_dropdown(self, theme, cx))
                } else {
                    None
                };
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(output)
                    .when_some(tasks_panel, |this, panel| this.child(panel))
                    .child(input_row)
            }
            BottomDrawerTab::Problems => self.render_problems_panel(theme, cx).flex_1().min_h_0(),
            BottomDrawerTab::Todos => {
                if !self.runner.todos_loading && !self.runner.todos_scanned {
                    self.runner.todos_scanned = true;
                    self.start_todo_scan(cx);
                }
                crate::todos_panel::render_todos_panel(self, theme, cx)
                    .flex_1()
                    .min_h_0()
            }
        };

        let left_offset = crate::tokens::RAIL_W
            + if self.session.workspace.sidebar_open || self.session.workspace.outline_open {
                crate::tokens::SIDEBAR_W
            } else {
                0.0
            }
            + if self.git_sidebar.open {
                crate::tokens::SIDEBAR_W
            } else {
                0.0
            };
        let drawer_h = self.runner.drawer_height.clamp(
            crate::tokens::BOTTOM_DRAWER_MIN_H,
            crate::tokens::BOTTOM_DRAWER_MAX_H,
        );

        div()
            .absolute()
            .left(px(left_offset))
            .right(px(0.0))
            .bottom(px(26.0))
            .h(px(drawer_h))
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_t_1()
            .border_color(gpui::rgb(theme.border_strong))
            .rounded_none()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
            .child(crate::resizers::drawer_resizer::render_drawer_resizer(
                left_offset,
                drawer_h,
                &self.runner,
                theme,
                cx,
            ))
    }
}
