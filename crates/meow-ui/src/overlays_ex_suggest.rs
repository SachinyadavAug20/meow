//! Live `:ex` command suggestion dropdown.
//!
//! Renders a sharp 0px suggestion panel directly beneath the command bar
//! when the editor is in `Mode::Command`. Filtered in real time as the user
//! types, with Tab/Enter/Up/Down navigation handled in `view_input.rs`.

use crate::theme::Theme;
use crate::view::EditorView;
use gpui::prelude::FluentBuilder;
use gpui::{Background, Div, ParentElement, Styled, div, px};
use meow_core::Mode;
use meow_engine::ex_suggestions::suggest_ex_commands;

/// Render the live ex-command suggestion dropdown beneath the command bar.
/// Returns an empty `div()` when not in Command mode or when there are no
/// suggestions to show.
pub(crate) fn render_ex_suggest(view: &EditorView, theme: &Theme) -> Div {
    if !matches!(view.session.vim.mode, Mode::Command) {
        return div();
    }
    let buf = &view.session.vim.command_buf;
    let suggestions = suggest_ex_commands(buf, 10);
    if suggestions.is_empty() {
        return div();
    }
    let selected = view.ex_suggest_idx.min(suggestions.len().saturating_sub(1));

    div()
        .absolute()
        .left(px(10.0))
        .right(px(10.0))
        .top(px(30.0)) // sits directly beneath the 26px command bar
        .max_w(px(520.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .flex()
        .flex_col()
        .children(suggestions.iter().enumerate().map(|(i, ex)| {
            let is_selected = i == selected;
            let mut row = div()
                .flex()
                .flex_row()
                .items_center()
                .px(px(8.0))
                .py(px(4.0))
                .cursor_pointer();
            if is_selected {
                row = row
                    .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                    .border_l_2()
                    .border_color(gpui::rgb(theme.accent));
            }
            let cmd_color = if is_selected {
                gpui::rgb(theme.accent)
            } else {
                gpui::rgb(theme.fg_primary)
            };
            row.child(
                div()
                    .w(px(90.0))
                    .flex_shrink_0()
                    .text_size(px(13.0))
                    .text_color(cmd_color)
                    .child(format!(":{}", ex.cmd)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(gpui::rgb(theme.fg_muted))
                            .child(ex.summary),
                    )
                    .when(!ex.args.is_empty(), |this| {
                        this.child(
                            div()
                                .w(px(70.0))
                                .text_size(px(11.0))
                                .text_color(gpui::rgb(theme.fg_muted))
                                .text_right()
                                .child(ex.args),
                        )
                    }),
            )
            .child(div().w(px(4.0)).flex_shrink_0())
        }))
        .child(
            div()
                .h(px(18.0))
                .flex()
                .items_center()
                .px(px(8.0))
                .border_t_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("↑↓ select   Tab complete   Enter run   Esc close"),
        )
}

impl EditorView {
    /// Apply the currently selected ex-command suggestion to `command_buf`.
    /// Returns `true` when a suggestion was applied.
    pub(crate) fn apply_ex_suggestion(&mut self) -> bool {
        let suggestions = suggest_ex_commands(&self.session.vim.command_buf, 10);
        if suggestions.is_empty() {
            return false;
        }
        let idx = self.ex_suggest_idx.min(suggestions.len().saturating_sub(1));
        let ex = suggestions[idx];
        let mut new_buf = ex.cmd.to_string();
        if !ex.args.is_empty() {
            new_buf.push(' ');
            new_buf.push_str(ex.args);
        }
        self.session.vim.command_buf = new_buf;
        self.ex_suggest_idx = 0;
        true
    }

    /// Move the ex-suggestion selection by `delta` (wrapping).
    pub(crate) fn move_ex_suggest_idx(&mut self, delta: isize) {
        let len = suggest_ex_commands(&self.session.vim.command_buf, 10).len();
        if len == 0 {
            return;
        }
        let cur = self.ex_suggest_idx;
        let new = if delta > 0 {
            (cur + 1) % len
        } else {
            cur.saturating_sub(1)
        };
        self.ex_suggest_idx = new;
    }
}
