//! Razor-sharp which-key floating hint overlay.
//!
//! Renders a crisp, 0px floating hint card at the bottom-right corner whenever
//! `VimEngine::which_key_menu()` returns `Some` and no modal is open.

use crate::theme::Theme;
use crate::view::EditorView;
use gpui::prelude::FluentBuilder;
use gpui::{Background, Div, ParentElement, Styled, div, px};
use meow_core::Mode;
use meow_engine::vim::VimEngine;

/// Render the which-key floating hint card.
/// Returns an empty `div()` when there is no active pending chord.
pub(crate) fn render_which_key(view: &EditorView, vim: &VimEngine, theme: &Theme) -> Div {
    // Don't show when a modal/picker is open.
    if view.session.is_dialog_open()
        || view.session.completion_state.rename.visible
        || view.palette_open
        || view.symbol_picker.open
        || view.ws_symbol_picker.open
        || view.recent_picker.open
        || view.branch_picker.open
        || view.snippet_picker.open
        || view.theme_picker_open
        || view.find_replace_open
        || view.luna_ui.luna_open
        || view.goto_line_input.is_some()
        || view.keybindings_open
        || matches!(view.session.vim.mode, Mode::Command)
        || matches!(view.session.vim.mode, Mode::Search { .. })
        || matches!(view.session.vim.mode, Mode::FilePicker)
        || matches!(view.session.vim.mode, Mode::LiveGrep)
        || matches!(view.session.vim.mode, Mode::FileExplorer)
    {
        return div();
    }

    let Some(menu) = vim.which_key_menu() else {
        return div();
    };
    if menu.entries.is_empty() {
        return div();
    }

    let entry_count = menu.entries.len();
    let two_col = entry_count > 6;

    div()
        .absolute()
        .right(px(14.0))
        .bottom(px(46.0)) // above the status bar
        .max_w(px(420.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .flex()
        .flex_col()
        .children([
            // Header strip: prefix badge + hint.
            div()
                .flex()
                .flex_row()
                .items_center()
                .px(px(8.0))
                .py(px(4.0))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(gpui::rgb(theme.accent))
                        .child(format!("{:>8}", menu.prefix)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Press next key · Esc to cancel"),
                ),
            // Entries grid.
            div()
                .flex()
                .when(two_col, |this| this.flex_wrap())
                .when(!two_col, |this| this.flex_col())
                .children(menu.entries.iter().map(|e| {
                    let mut cell = div()
                        .px(px(8.0))
                        .py(px(3.0))
                        .text_size(px(12.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(e.key);
                    if e.is_group {
                        cell = cell
                            .text_color(gpui::rgb(theme.accent))
                            .font_weight(gpui::FontWeight::BOLD);
                    }
                    let desc = div()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(e.desc);
                    if two_col {
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .w(px(200.0))
                            .px(px(6.0))
                            .py(px(2.0))
                            .child(cell)
                            .child(desc)
                    } else {
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .px(px(8.0))
                            .py(px(2.5))
                            .child(cell)
                            .child(desc)
                    }
                })),
        ])
}
