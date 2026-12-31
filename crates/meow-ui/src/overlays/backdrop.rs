//! Core overlays: command bar (`:`), search bar (`/` / `?`), and the modal
//! backdrop primitive. File picker and find widget live in
//! [`crate::overlays::overlays_find`].

use gpui::{
    Background, Div, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Styled, div, px,
};
use meow_core::Mode;

use crate::theme::Theme;
use crate::view::EditorView;
use meow_engine::vim::VimEngine;

/// A full-window dimmed backdrop that wraps a centered overlay card
/// (fuzzy finder, live grep, theme picker, command palette).
///
/// The backdrop is `.absolute().inset_0().size_full()` and attached directly
/// as a child of the `.relative().size_full()` root container, so it renders
/// dead-center over the whole window — on the Home Screen or in an open file
/// — instead of being laid out to the right of the flex `main_panel`.
///
/// `on_backdrop` runs when the dimmed area (not the card) is clicked.
pub fn modal_backdrop<F>(cx: &mut gpui::Context<EditorView>, card: Div, on_backdrop: F) -> Div
where
    F: Fn(&mut EditorView, &mut gpui::Context<EditorView>) + 'static,
{
    div()
        .absolute()
        .inset_0()
        .size_full()
        .bg(Background::from(gpui::Rgba {
            r: 0x00 as f32 / 255.0,
            g: 0x00 as f32 / 255.0,
            b: 0x00 as f32 / 255.0,
            a: 0.55,
        }))
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                on_backdrop(this, cx);
            }),
        )
        .child(card.on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        }))
}

/// Render the command input bar (`:`). A flow element meant to be placed just
/// above the status bar.
pub fn render_command_bar(vim: &VimEngine, theme: &Theme) -> Div {
    div()
        .h(px(26.0))
        .bg(Background::from(gpui::rgb(theme.status_bg)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border))
        .flex()
        .items_center()
        .pl(px(10.0))
        .child(
            div()
                .text_color(gpui::rgb(theme.mode_command))
                .font_weight(FontWeight::BOLD)
                .child(":"),
        )
        .child(
            div()
                .text_color(gpui::rgb(theme.foreground))
                .child(vim.command_buf.clone()),
        )
        .child(render_cursor_block(theme))
}

/// Render the search input bar (`/` or `?`). A flow element meant to be placed
/// just above the status bar.
pub fn render_search_bar(vim: &VimEngine, theme: &Theme) -> Div {
    let prefix = match vim.mode {
        Mode::Search { forward: true } => "/",
        Mode::Search { forward: false } => "?",
        _ => "",
    };
    let indicator = match vim.mode {
        Mode::Search { forward: true } => " ↓",
        Mode::Search { forward: false } => " ↑",
        _ => "",
    };
    div()
        .h(px(26.0))
        .bg(Background::from(gpui::rgb(theme.status_bg)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border))
        .flex()
        .items_center()
        .pl(px(10.0))
        .child(
            div()
                .text_color(gpui::rgb(theme.cursor))
                .font_weight(FontWeight::BOLD)
                .child(prefix),
        )
        .child(
            div()
                .text_color(gpui::rgb(theme.foreground))
                .child(vim.search_buf.clone()),
        )
        .child(render_cursor_block(theme))
        .child(
            div()
                .text_color(gpui::rgb(theme.gutter_fg))
                .child(indicator),
        )
}

/// A small blinking block cursor painted after the input text.
fn render_cursor_block(theme: &Theme) -> impl IntoElement {
    div()
        .w(px(8.0))
        .h(px(16.0))
        .bg(Background::from(gpui::rgb(theme.foreground)))
        .ml(px(2.0))
}
