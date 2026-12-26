//! Find & Replace overlay bar (Ctrl+H). Sharp `0px` grid: `rounded_none`,
//! `theme.fg_primary` on inputs, `theme.accent_fg()` on primary buttons.
//!
//! Anchored at the **top-right of the editor canvas** (just below the
//! breadcrumb bar) so the Status Bar stays 100% unobstructed.

use crate::find_replace_buttons::{
    action_key, keycap, primary_button, secondary_button, toggle_chip,
};
use crate::minimap_layout::MINIMAP_WIDTH;
use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use gpui::{Background, Div, InteractiveElement, ParentElement, SharedString, Styled, div, px};

/// Top offset of the Find & Replace bar: below Tab Bar + Breadcrumb + 8px gap.
const FIND_REPLACE_TOP: f32 = TAB_BAR_H + BREADCRUMB_H + 8.0;
/// Right offset: leaves room for the minimap + 16px gap.
const FIND_REPLACE_RIGHT: f32 = MINIMAP_WIDTH + 16.0;
/// Fixed width of the bar.
const FIND_REPLACE_W: f32 = 460.0;

/// Render the Find & Replace bar. Returns an empty `div()` when closed.
pub fn render_find_replace_bar(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.find_replace_open {
        return div();
    }

    let state = &view.find_replace;
    let active = state.active_index.unwrap_or(0);
    let total = state.matches.len();
    let match_info = if total > 0 {
        format!("{} / {}", active + 1, total)
    } else {
        "0 / 0".to_string()
    };

    let is_replace_focused = view.find_replace_focus;
    let blink_on = view.luna_ui.composer_blink_on;
    let make_caret = |visible: bool| {
        div()
            .w(px(2.0))
            .h(px(14.0))
            .flex_shrink_0()
            .rounded_none()
            .bg(if visible {
                Background::from(gpui::rgb(theme.accent))
            } else {
                Background::from(gpui::transparent_black())
            })
    };

    // Outer container: top-right of canvas, never covers the Status Bar.
    let mut bar = div()
        .absolute()
        .top(px(FIND_REPLACE_TOP))
        .right(px(FIND_REPLACE_RIGHT))
        .w(px(FIND_REPLACE_W))
        .border_t_2()
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .rounded_none()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_SM));

    // --- Row 1: Find ------------------------------------------------------
    let find_input = div()
        .flex_1()
        .min_w_0()
        .min_w(px(160.0))
        .flex()
        .items_center()
        .gap(px(2.0))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(if !is_replace_focused {
            Background::from(gpui::rgb(theme.bg_hover))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(if !is_replace_focused {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .rounded_none()
        .text_size(px(13.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .whitespace_nowrap()
        .cursor_text()
        .child(state.query.clone())
        .child(if !is_replace_focused {
            make_caret(blink_on)
        } else {
            div()
        })
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |view, _event, _window, mut_cx| {
                view.find_replace_focus = false;
                view.reset_composer_blink(mut_cx);
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        );

    bar = bar.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(SPACE_XS))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .whitespace_nowrap()
                    .child("Find"),
            )
            .child(find_input)
            .child(
                toggle_chip(theme, "Aa", state.case_sensitive).on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |view, _event, _window, mut_cx| {
                        view.find_replace.case_sensitive = !view.find_replace.case_sensitive;
                        if let Some(buf) = view.session.workspace.active_buffer() {
                            view.find_replace.find_all(buf);
                        }
                        mut_cx.stop_propagation();
                        mut_cx.notify();
                    }),
                ),
            )
            .child(toggle_chip(theme, ".*", state.use_regex).on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |view, _event, _window, mut_cx| {
                    view.find_replace.use_regex = !view.find_replace.use_regex;
                    if let Some(buf) = view.session.workspace.active_buffer() {
                        view.find_replace.find_all(buf);
                    }
                    mut_cx.stop_propagation();
                    mut_cx.notify();
                }),
            ))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .whitespace_nowrap()
                    .child(SharedString::from(match_info)),
            )
            .child(div().flex_1())
            .child(action_key("↑", theme, false).on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |view, _event, _window, mut_cx| {
                    view.find_replace.prev_match();
                    mut_cx.stop_propagation();
                    mut_cx.notify();
                }),
            ))
            .child(action_key("↓", theme, false).on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |view, _event, _window, mut_cx| {
                    view.find_replace.next_match();
                    mut_cx.stop_propagation();
                    mut_cx.notify();
                }),
            ))
            .child(keycap("Esc", theme).on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |view, _event, _window, mut_cx| {
                    view.pop_top_focus_layer(mut_cx);
                    mut_cx.stop_propagation();
                }),
            )),
    );

    // --- Row 2: Replace ---------------------------------------------------
    let replace_input = div()
        .flex_1()
        .min_w_0()
        .min_w(px(160.0))
        .flex()
        .items_center()
        .gap(px(2.0))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(if is_replace_focused {
            Background::from(gpui::rgb(theme.bg_hover))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(if is_replace_focused {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .rounded_none()
        .text_size(px(13.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .whitespace_nowrap()
        .cursor_text()
        .child(state.replacement.clone())
        .child(if is_replace_focused {
            make_caret(blink_on)
        } else {
            div()
        })
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |view, _event, _window, mut_cx| {
                view.find_replace_focus = true;
                view.reset_composer_blink(mut_cx);
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        );

    bar = bar.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(SPACE_XS))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .whitespace_nowrap()
                    .child("Replace"),
            )
            .child(replace_input)
            .child(div().flex_1())
            .child(secondary_button("Replace", theme).on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |view, _event, _window, mut_cx| {
                    mut_cx.stop_propagation();
                    view.find_replace_replace_current(mut_cx);
                }),
            ))
            .child(primary_button("All", theme).on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |view, _event, _window, mut_cx| {
                    mut_cx.stop_propagation();
                    view.find_replace_replace_all(mut_cx);
                }),
            )),
    );

    bar
}

#[cfg(test)]
mod tests {
    use super::{FIND_REPLACE_RIGHT, FIND_REPLACE_TOP, FIND_REPLACE_W};
    use meow_engine::find_replace::FindReplaceState;

    #[test]
    fn match_info_formats() {
        let _state = FindReplaceState::new();
        assert_eq!(_state.match_count(), 0);
        assert!(!_state.has_active());
    }

    #[test]
    fn layout_constants_are_sane() {
        const { assert!(FIND_REPLACE_TOP > 0.0) };
        const { assert!(FIND_REPLACE_RIGHT > 0.0) };
        const { assert!(FIND_REPLACE_W > 0.0) };
    }
}
