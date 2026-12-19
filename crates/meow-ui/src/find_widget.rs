//! Floating find pill rendered at the top-right of the editor canvas when a
//! search (`/` / `?`) is active. Shows the query, `[current/total]` match
//! badge, prev/next match buttons, case-sensitivity toggle, and close button.
//!
//! All buttons use `KEYCAP_H` (18px) uniform sizing with crisp SVG icons — no
//! raw Unicode glyphs — and the pill is anchored flush in the top-right corner
//! of the editor canvas, respecting the minimap width so it never overlaps.
use gpui::{Background, InteractiveElement, MouseButton, ParentElement, Styled, div, px};
use meow_core::Mode;

use crate::icons::{chevron_down_icon, chevron_up_icon, close_icon};
use crate::theme::Theme;
use crate::tokens::{ICON_XS, KEYCAP_FONT, KEYCAP_H, KEYCAP_PAD_X, TEXT_CHROME};
use crate::view::EditorView;
use meow_engine::VimEngine;

/// Floating find pill rendered at the top-right of the editor canvas when a
/// search (`/` / `?`) is active. Shows the query, `[current/total]` match
/// badge, prev/next match buttons, case-sensitivity toggle, and close button.
pub fn render_find_widget(
    vim: &VimEngine,
    match_info: Option<&str>,
    case_sensitive: bool,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> gpui::Div {
    let _forward = matches!(vim.mode, Mode::Search { forward: true });

    let query_div = div()
        .text_color(gpui::rgb(theme.foreground))
        .text_size(px(12.0))
        .child(if vim.search_buf.is_empty() {
            div().text_color(gpui::rgb(theme.fg_muted)).child("Find")
        } else {
            div().child(format!("/{}", vim.search_buf))
        });

    let nav_btn = |glyph: gpui::Svg, forward: bool| {
        div()
            .w(px(KEYCAP_H))
            .h(px(KEYCAP_H))
            .flex()
            .items_center()
            .justify_center()
            .rounded_none()
            .cursor_pointer()
            .text_size(px(KEYCAP_FONT))
            .text_color(gpui::rgb(theme.fg_secondary))
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .border_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .child(glyph)
            .hover(|s| {
                s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                    .text_color(gpui::rgb(theme.accent))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this: &mut EditorView, _event, window, mut_cx| {
                    this.find_next(window, forward, mut_cx);
                    mut_cx.stop_propagation();
                }),
            )
    };

    let case_btn = div()
        .w(px(KEYCAP_H))
        .h(px(KEYCAP_H))
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .cursor_pointer()
        .text_size(px(KEYCAP_FONT))
        .text_color(if case_sensitive {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child("Aa")
        .hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                .text_color(gpui::rgb(theme.accent))
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _event, _window, mut_cx| {
                this.toggle_search_case(mut_cx);
                mut_cx.stop_propagation();
            }),
        );

    let close_btn = div()
        .w(px(KEYCAP_H))
        .h(px(KEYCAP_H))
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .cursor_pointer()
        .text_size(px(ICON_XS))
        .text_color(gpui::rgb(theme.fg_secondary))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(close_icon(ICON_XS).text_color(gpui::rgb(theme.fg_secondary)))
        .hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                .text_color(gpui::rgb(theme.error))
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _event, _window, mut_cx| {
                this.close_search(mut_cx);
                mut_cx.stop_propagation();
            }),
        );

    let badge = match_info.map(|info| {
        div()
            .px(px(KEYCAP_PAD_X))
            .py(px(3.0))
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .border_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_secondary))
            .rounded_none()
            .child(info.to_string())
    });

    div()
        .absolute()
        .right(px(14.0))
        .top(px(14.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .px(px(10.0))
        .py(px(6.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_active))
        .rounded_none()
        .child(query_div)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(badge.unwrap_or_else(|| div()))
                .child(nav_btn(chevron_up_icon(ICON_XS, theme.fg_secondary), false))
                .child(nav_btn(
                    chevron_down_icon(ICON_XS, theme.fg_secondary),
                    true,
                ))
                .child(case_btn)
                .child(close_btn),
        )
}
