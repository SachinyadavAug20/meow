//! Lightweight bottom Command Runner drawer (`Ctrl+\``).
//!
//! Executes a shell command on a background OS thread via plain
//! `std::process::Command` (zero PTY bloat) and streams stdout+stderr lines
//! into a scrollable monospace output pane. Preset chips (Check, Test, Git
//! Status), Stop while running, Clear, and a primary "Send to Luna" CTA that
//! attaches the last 80 output lines to the Luna composer.

use gpui::prelude::*;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, font, px,
};

use crate::runner_buttons::{clear_button, close_button, send_to_luna_button, stop_button};
use crate::runner_state::BottomDrawerTab;
use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::EditorView;

impl EditorView {
    /// Render the bottom Command Runner drawer.
    ///
    /// Sharp `0px` corners, `h(px(220.0))`, `bg_panel`, `border_t_1
    /// border_strong`. Three crisp tabs (Runner | Problems | TODOs) sit in the
    /// header; TODOs lists workspace TODO/FIXME/HACK/BUG comments with
    /// click-to-jump and a 1-click "Solve with Luna" action. At most one
    /// primary CTA ("Send to Luna") per panel.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_runner_drawer(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let diag_count = BottomDrawerTab::diagnostic_count(self);
        let has_errors = BottomDrawerTab::has_errors(self);
        let todo_count = BottomDrawerTab::todo_count(self);
        let tab_color = if has_errors {
            theme.error
        } else if diag_count > 0 {
            theme.warning
        } else {
            theme.fg_muted
        };

        let status_text = if self.runner.running {
            "Running".to_string()
        } else if let Some(code) = self.runner.exit_code {
            if code == 0 {
                "Exit 0".to_string()
            } else {
                format!("Exit {code}")
            }
        } else {
            "Idle".to_string()
        };
        let status_color = if self.runner.running {
            theme.accent
        } else if self.runner.exit_code == Some(0) || self.runner.exit_code.is_none() {
            theme.success
        } else {
            theme.error
        };

        // Header tab bar: Runner | Problems({count}) | TODOs({count}).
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
                    .flex()
                    .gap(px(0.0))
                    .border_b_1()
                    .border_color(gpui::rgb(theme.border_strong))
                    .child(self.runner_tab_button(
                        theme,
                        cx,
                        BottomDrawerTab::Runner,
                        diag_count,
                        true,
                    ))
                    .child(self.runner_tab_button(
                        theme,
                        cx,
                        BottomDrawerTab::Problems,
                        diag_count,
                        false,
                    ))
                    .child(self.runner_tab_button(
                        theme,
                        cx,
                        BottomDrawerTab::Todos,
                        todo_count,
                        false,
                    )),
            )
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
            .child(if self.runner.running {
                stop_button(theme, cx)
            } else {
                div()
            })
            .child(clear_button(theme, cx))
            .child(close_button(theme, cx));

        let body = match self.runner.tab {
            BottomDrawerTab::Runner => {
                let output = div()
                    .id("runner-output")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.runner.scroll)
                    .bg(Background::from(gpui::rgb(theme.background)))
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .font(font(theme.code_font.clone()))
                    .p(px(SPACE_MD))
                    .children(
                        self.runner
                            .output_lines
                            .iter()
                            .enumerate()
                            .map(|(i, line)| div().id(("runner-line", i)).child(line.clone())),
                    );
                let input_row = div()
                    .h(px(30.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_MD))
                    .px(px(SPACE_MD))
                    .bg(Background::from(gpui::rgb(theme.bg_panel)))
                    .border_t_1()
                    .border_color(gpui::rgb(theme.border_strong))
                    .cursor_pointer()
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(move |view, _event, _window, mut_cx| {
                            mut_cx.stop_propagation();
                            view.runner.focused_input = true;
                        }),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(theme.fg_muted))
                            .child("$"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(theme.fg_primary))
                            .child(if self.runner.input.is_empty() {
                                "Type a command (e.g. cargo test --lib)".to_string()
                            } else {
                                self.runner.input.clone()
                            }),
                    );
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(output)
                    .child(input_row)
            }
            BottomDrawerTab::Problems => self.render_problems_panel(theme, cx).flex_1().min_h_0(),
            BottomDrawerTab::Todos => {
                // Kick off a background TODO scan when the tab opens, but only
                // once per session (todos_scanned) so we never infinite-loop
                // scanning an empty workspace.
                if !self.runner.todos_loading && !self.runner.todos_scanned {
                    self.runner.todos_scanned = true;
                    self.start_todo_scan(cx);
                }
                crate::todos_panel::render_todos_panel(self, theme, cx)
                    .flex_1()
                    .min_h_0()
            }
        };

        div()
            .absolute()
            .left(px(0.0))
            .right(px(0.0))
            .bottom(px(26.0))
            .h(px(220.0))
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_t_1()
            .border_color(gpui::rgb(theme.border_strong))
            .rounded_none()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
    }

    /// A single bottom-drawer tab button: `Runner` or `Problems({count})`.
    ///
    /// Sharp `0px` with an active bottom accent stripe. Active tab shows
    /// `theme.accent`; inactive shows `theme.fg_secondary`.
    fn runner_tab_button(
        &mut self,
        theme: &Theme,
        cx: &mut Context<Self>,
        tab: BottomDrawerTab,
        diag_count: usize,
        is_runner: bool,
    ) -> Div {
        let active = self.runner.tab == tab;
        let label = if is_runner {
            tab.label().to_string()
        } else {
            format!("{} ({diag_count})", tab.label())
        };
        div()
            .h(px(30.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .px(px(SPACE_MD))
            .text_size(px(TEXT_CHROME))
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(if active {
                gpui::rgb(theme.accent)
            } else {
                gpui::rgb(theme.fg_secondary)
            })
            .bg(if active {
                Background::from(gpui::rgb(theme.bg_elevated))
            } else {
                Background::from(gpui::rgb(theme.bg_panel))
            })
            .border_b_1()
            .border_color(if active {
                gpui::rgb(theme.border_active)
            } else {
                gpui::rgb(theme.border_strong)
            })
            .rounded_none()
            .cursor_pointer()
            .child(label)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, mut_cx| {
                    this.runner.tab = tab;
                    mut_cx.stop_propagation();
                    mut_cx.notify();
                }),
            )
    }
}
