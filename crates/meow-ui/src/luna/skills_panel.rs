//! Skills tab panel for the Luna dock.
//!
//! Shows installed skills with Enable / Disable toggles (persisted to
//! `.meow/skills_state.json`), a live search bar with blinking caret, a
//! built-in marketplace catalog, and a Pull Marketplace button that fetches
//! a remote skills index and installs one-click.
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    luna::input_editing_cursor::cursor_byte_offset, luna::skills_list, luna::skills_marketplace,
    theme::Theme, tokens::*, view::EditorView,
};

use skills_list::render_skills_list;
use skills_marketplace::render_marketplace_panel;

/// Render the Skills tab content.
pub(crate) fn render_skills_panel(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let focused =
        view.luna_ui.focused_luna_field == Some(crate::luna::state::LunaInputField::SkillsSearch);
    let blink_on = focused && view.luna_ui.composer_blink_on;

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("Skills"),
        )
        .child(render_skills_search(view, cx, theme, focused, blink_on))
        .child(render_skills_list(view, cx, theme))
        .child(render_marketplace_panel(view, cx, theme))
}

/// Search bar for the Skills tab with blinking caret.
fn render_skills_search(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    focused: bool,
    blink_on: bool,
) -> Div {
    let query = &view.luna_ui.skills_search;
    let cursor = query.chars().count();

    let input = if query.is_empty() {
        render_skills_empty_input(focused, blink_on, theme)
    } else {
        render_skills_input_line(query, cursor, blink_on, theme)
    };

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(if focused {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .rounded_none()
        .w_full()
        .min_w_0()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.focus_stack
                    .push(crate::focus_stack::UiLayer::LunaSkillsSearch);
                this.luna_ui.focused_luna_field =
                    Some(crate::luna::state::LunaInputField::SkillsSearch);
                this.luna_ui.composer_focused = false;
                this.reset_composer_blink(mut_cx);
                mut_cx.notify();
            }),
        )
        .child(input)
}

/// Empty search input: blinking caret before the muted placeholder.
fn render_skills_empty_input(focused: bool, blink_on: bool, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .child(if focused {
            render_skills_caret(blink_on, theme)
        } else {
            div()
        })
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Search skills…"),
        )
}

/// One input line: `before | caret | after` on the cursor line.
fn render_skills_input_line(query: &str, cursor: usize, blink_on: bool, theme: &Theme) -> Div {
    let byte = cursor_byte_offset(query, cursor.min(query.chars().count()));
    let before = &query[..byte];
    let after = &query[byte..];

    div()
        .flex()
        .flex_row()
        .items_center()
        .child(div().child(before.to_string()))
        .child(render_skills_caret(blink_on, theme))
        .child(div().child(after.to_string()))
}

/// Blinking 2px × 16px caret in `theme.accent`.
fn render_skills_caret(blink_on: bool, theme: &Theme) -> Div {
    div()
        .w(px(2.0))
        .h(px(16.0))
        .flex_shrink_0()
        .rounded_none()
        .bg(if blink_on {
            gpui::Background::from(gpui::rgb(theme.accent))
        } else {
            gpui::Background::from(gpui::rgb(theme.bg_panel))
        })
}
