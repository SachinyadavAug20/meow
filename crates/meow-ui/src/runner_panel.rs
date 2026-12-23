//! Lightweight bottom Command Runner drawer (`Ctrl+\``).
//!
//! Executes a shell command on a background OS thread via plain
//! `std::process::Command` (zero PTY bloat) and streams stdout+stderr lines
//! into a scrollable monospace output pane. Preset chips (Check, Test, Git
//! Status), Stop while running, Clear, and a primary "Send to Luna" CTA that
//! attaches the last 80 output lines to the Luna composer.

use gpui::prelude::*;
use gpui::{Background, Div, FontWeight, div, font, px};

use crate::runner_buttons::{chip, clear_button, close_button, send_to_luna_button, stop_button};
use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::EditorView;

impl EditorView {
    /// Render the bottom Command Runner drawer.
    ///
    /// Sharp `0px` corners, `h(px(220.0))`, `bg_panel`, `border_t_1
    /// border_strong`. At most one primary CTA ("Send to Luna") per panel.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_runner_drawer(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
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
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child("Runner"),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .gap(px(6.0))
                    .child(chip(theme, "Check", "cargo check", cx))
                    .child(chip(theme, "Test", "cargo test --lib", cx))
                    .child(chip(theme, "Git Status", "git status -sb", cx)),
            )
            .child(
                div()
                    .flex_shrink_0()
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
            .child(output)
            .child(input_row)
    }
}
